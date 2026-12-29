use std::iter::Peekable;
use std::str::Chars;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::search::{Batch, Entry};

use crate::tables::{Findable, NewFindable};

const MOST_TITLE: usize = 300;
const PIECE: usize = 24_000;
const MOST_PIECES: usize = 20;
const AT_ONCE: usize = 40;
const LEAST: usize = 50;
const SILENT: [&str; 14] = [
    "begin",
    "end",
    "usepackage",
    "RequirePackage",
    "documentclass",
    "usetheme",
    "usetikzlibrary",
    "label",
    "ref",
    "eqref",
    "cref",
    "Cref",
    "includegraphics",
    "lstset",
];
const KINDS: [&str; 5] = ["tex", "ltx", "bib", "md", "txt"];

#[data]
pub struct ProjectWork {
    pub project: Id,
}

#[acloud::jobs]
pub mod work {
    use acloud::prelude::*;

    use super::ProjectWork;

    #[job]
    fn index_project(work: ProjectWork) -> Result<()> {
        super::follow(work.project)
    }
}

pub fn soon(project: Id) -> Result<()> {
    work::INDEX_PROJECT
        .key(project.to_string())
        .enqueue(&ProjectWork { project })
}

fn is_findable(path: &str) -> bool {
    let end = path.rsplit_once('.').map_or("", |(_, end)| end);
    KINDS.iter().any(|kind| kind.eq_ignore_ascii_case(end))
}

fn fitting(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes)]
}

type Signs<'a> = Peekable<Chars<'a>>;

fn skip_given(rest: &mut Signs) {
    while let Some(open) = rest.next_if(|next| matches!(next, '{' | '[')) {
        let close = if open == '{' { '}' } else { ']' };
        while rest
            .next_if(|next| *next != close && *next != '\n')
            .is_some()
        {}
        rest.next_if_eq(&close);
    }
}

fn command(rest: &mut Signs, words: &mut String) {
    let mut name = String::new();
    while let Some(letter) = rest.next_if(char::is_ascii_alphabetic) {
        name.push(letter);
    }
    if !name.is_empty() {
        rest.next_if_eq(&'*');
        if SILENT.contains(&name.as_str()) {
            skip_given(rest);
        }
        words.push(' ');
    } else if let Some(next) = rest.next() {
        words.push(if "%&#_$".contains(next) { next } else { ' ' });
    }
}

pub fn plain(source: &str) -> String {
    let mut words = String::with_capacity(source.len());
    let mut rest = source.chars().peekable();
    while let Some(sign) = rest.next() {
        match sign {
            '\\' => command(&mut rest, &mut words),
            '%' => while rest.next_if(|next| *next != '\n').is_some() {},
            '{' | '}' | '[' | ']' | '$' | '&' | '~' => words.push(' '),
            sign => words.push(sign),
        }
    }
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pieces(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while !rest.is_empty() && found.len() < MOST_PIECES {
        let piece = fitting(rest, PIECE);
        let end = match piece.rfind(' ') {
            Some(at) if piece.len() < rest.len() && at > 0 => at,
            _ => piece.len(),
        };
        found.push(rest[..end].to_owned());
        rest = rest[end..].trim_start();
    }
    if found.is_empty() {
        found.push(String::new());
    }
    found
}

fn id_of(project: Id, entry: Option<Id>, piece: usize) -> String {
    match entry {
        Some(entry) => format!("e{entry}.{piece}"),
        None => format!("p{project}.{piece}"),
    }
}

type Row = (Option<Id>, String, Timestamp, i32);

struct Wanted {
    entry: Option<Id>,
    title: String,
    changed_at: Timestamp,
}

fn wanted(project: Id) -> Result<Vec<Wanted>> {
    let found: Option<(String, Timestamp)> =
        statement("SELECT title, created_at FROM project WHERE id = $1 AND trashed_at IS NULL")
            .bind(project)
            .one()?;
    let Some((title, created_at)) = found else {
        return Ok(Vec::new());
    };
    let rows: Vec<(Id, String, Timestamp)> = statement(
        "SELECT id, path, changed_at FROM entry WHERE project = $1 AND kind = 'text' ORDER BY id",
    )
    .bind(project)
    .rows()?;
    let texts = rows
        .into_iter()
        .filter(|(_, path, _)| is_findable(path))
        .map(|(id, path, changed_at)| Wanted {
            entry: Some(id),
            title: fitting(&format!("{title}: {path}"), MOST_TITLE).to_owned(),
            changed_at,
        });
    let own = Wanted {
        entry: None,
        title: title.clone(),
        changed_at: created_at,
    };
    Ok(std::iter::once(own).chain(texts).collect())
}

fn written(
    project: Id,
    entry: Option<Id>,
    title: &str,
    changed_at: Timestamp,
) -> Result<Vec<Entry>> {
    let body: Option<(String,)> = match entry {
        Some(entry) => statement("SELECT body FROM entry WHERE id = $1")
            .bind(entry)
            .one()?,
        None => None,
    };
    let text = body.map(|(body,)| plain(&body)).unwrap_or_default();
    let path = entry.map_or_else(
        || format!("/projects/{project}"),
        |entry| format!("/projects/{project}?file={entry}"),
    );
    let made = pieces(&text)
        .into_iter()
        .enumerate()
        .map(|(at, text)| Entry {
            id: id_of(project, entry, at),
            about: vec![Subject::new("project", project)],
            title: title.to_owned(),
            text,
            path: path.clone(),
            changed_at,
        });
    Ok(made.collect())
}

fn follow(project: Id) -> Result<()> {
    let held: Vec<Row> =
        statement("SELECT entry, title, changed_at, pieces FROM findable WHERE project = $1")
            .bind(project)
            .rows()?;
    let wanted = wanted(project)?;
    let mut gone = Vec::new();
    for (entry, _, _, pieces) in &held {
        if wanted.iter().all(|one| one.entry != *entry) {
            gone.extend((0..usize::try_from(*pieces)?).map(|at| id_of(project, *entry, at)));
            forget(project, *entry)?;
        }
    }
    let mut put = Vec::new();
    let mut is_more = false;
    for Wanted {
        entry,
        title,
        changed_at,
    } in wanted
    {
        let before = held.iter().find(|(one, ..)| *one == entry);
        if before.is_some_and(|(_, old, at, _)| *old == title && *at == changed_at) {
            continue;
        }
        if put.len() >= AT_ONCE / 2 {
            is_more = true;
            break;
        }
        let made = written(project, entry, &title, changed_at)?;
        let old = before.map_or(0, |(.., pieces)| usize::try_from(*pieces).unwrap_or(0));
        gone.extend((made.len()..old).map(|at| id_of(project, entry, at)));
        forget(project, entry)?;
        Findable::insert(NewFindable {
            project,
            entry,
            title,
            changed_at,
            pieces: i32::try_from(made.len())?,
        })?;
        put.extend(made);
    }
    for some in gone.chunks(LEAST) {
        acloud::search::remove(some)?;
    }
    if !put.is_empty() {
        acloud::search::put(&put)?;
    }
    if is_more { soon(project) } else { Ok(()) }
}

fn forget(project: Id, entry: Option<Id>) -> Result<()> {
    statement("DELETE FROM findable WHERE project = $1 AND entry IS NOT DISTINCT FROM $2")
        .bind(project)
        .bind(entry)
        .execute()?;
    Ok(())
}

pub fn drop_all(project: Id) -> Result<()> {
    let held: Vec<(Option<Id>, i32)> =
        statement("SELECT entry, pieces FROM findable WHERE project = $1")
            .bind(project)
            .rows()?;
    let mut gone = Vec::new();
    for (entry, pieces) in held {
        gone.extend((0..usize::try_from(pieces)?).map(|at| id_of(project, entry, at)));
    }
    for some in gone.chunks(LEAST) {
        acloud::search::remove(some)?;
    }
    Ok(())
}

pub fn everything(after: Option<String>, limit: u32) -> Result<Batch> {
    let after: i64 = after.and_then(|id| id.parse().ok()).unwrap_or(0);
    let most = i64::try_from(AT_ONCE)?.min(i64::from(limit)).max(1);
    let rows: Vec<(Id, Id, Option<Id>, String, Timestamp, i32)> = statement(
        "SELECT id, project, entry, title, changed_at, pieces FROM findable
         WHERE id > $1 ORDER BY id LIMIT $2",
    )
    .bind(after)
    .bind(most)
    .rows()?;
    let mut entries: Vec<Entry> = Vec::new();
    let mut next = None;
    for (id, project, entry, title, changed_at, pieces) in rows {
        let room = usize::try_from(most)?.saturating_sub(entries.len());
        if next.is_some() && usize::try_from(pieces)? > room {
            break;
        }
        entries.extend(written(project, entry, &title, changed_at)?);
        next = Some(id.to_string());
    }
    Ok(Batch { entries, next })
}

#[cfg(test)]
mod tests {
    use super::{PIECE, pieces, plain};

    #[test]
    fn only_the_words_are_read() {
        let source = "\\section*{Tides}% no\n5\\,\\% of $x$ \\\\ \\emph{the} sea";
        assert_eq!(plain(source), "Tides 5 % of x the sea");
        let source = "\\begin{figure}[ht]\\label{fig:a} A quay\\end{figure} \\begin{open";
        assert_eq!(plain(source), "A quay");
    }

    #[test]
    fn a_long_text_is_cut_between_words() {
        let text = "wörter ".repeat(PIECE / 4);
        let found = pieces(text.trim_end());
        assert!(found.len() > 1 && found.iter().all(|one| one.len() <= PIECE));
        assert_eq!(found.join(" "), text.trim_end());
        assert_eq!(pieces(""), [""]);
    }
}
