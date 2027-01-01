use std::collections::BTreeSet;

use acloud::blobs;
use acloud::db::{self, statement};
use acloud::pages::{Answer, data};
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{Asking, Chosen, MOST_NAME, PER_PAGE, allowed, is_source, word};
use crate::access::Held;
use crate::language::refuse;
use crate::{sources, taking};

const MOST_ENTRIES: usize = 1500;
const MOST_NAMED: usize = 5;
const MOST_WORDS: usize = 60;
const FILE: &str = "zotero.bib";

#[data]
struct Came {
    fresh: Vec<taking::Fresh>,
    missing: usize,
    names: Vec<String>,
}

#[derive(Default)]
struct Found {
    entries: Vec<String>,
    without: Vec<String>,
}

fn joined(pages: &[String]) -> String {
    let mut known = BTreeSet::new();
    let mut whole = String::new();
    for entry in pages.iter().flat_map(|page| sources::entries(page)) {
        let Some((start, rest)) = entry.split_once(',') else {
            continue;
        };
        let mut head = start.to_owned();
        let mut number = 2;
        while !known.insert(head.to_lowercase()) {
            head = format!("{start}-{number}");
            number += 1;
        }
        whole.push_str(&format!("{head},{rest}\n\n"));
    }
    whole
}

fn too_many() -> Error {
    refuse(
        "This list has more than 1,500 sources. Choose a collection in it",
        "Diese Liste hat mehr als 1.500 Quellen. Wähle eine Sammlung darin",
    )
}

fn read(asking: &mut Asking, source: &str) -> Result<Found> {
    let mut found = Found::default();
    for start in (0..MOST_ENTRIES).step_by(PER_PAGE) {
        let reply = asking.ask(&format!(
            "{source}/items/top?format=json&include=bibtex&sort=dateAdded&direction=asc&limit={PER_PAGE}&start={start}"
        ))?;
        let total = reply
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("total-results"));
        let total: Option<usize> = total.and_then(|(_, total)| total.parse().ok());
        if total.is_some_and(|total| total > MOST_ENTRIES) {
            return Err(too_many());
        }
        let page: Vec<Value> = reply.json()?;
        let is_last = total.map_or(page.is_empty(), |total| start + PER_PAGE >= total);
        for one in &page {
            let entry = one["bibtex"].as_str().unwrap_or_default();
            match sources::entries(entry).is_empty() {
                true => found.without.push(word(one, "/key")),
                false => found.entries.push(entry.to_owned()),
            }
        }
        if is_last {
            break;
        }
    }
    Ok(found)
}

fn plain(note: &str) -> String {
    let mut is_tag = false;
    let words = note.chars().filter(|sign| {
        let is_shown = !is_tag && *sign != '<';
        is_tag = *sign == '<' || (is_tag && *sign != '>');
        is_shown
    });
    let words: String = words.collect();
    let words = words.replace("&nbsp;", " ").replace("&lt;", "<");
    words.replace("&gt;", ">").replace("&amp;", "&")
}

fn named(asking: &mut Asking, source: &str, without: &[String]) -> Result<Vec<String>> {
    let is_key = |key: &&String| key.len() == 8 && key.bytes().all(|b| b.is_ascii_alphanumeric());
    let keys = without.iter().filter(is_key).take(MOST_NAMED);
    let keys = keys.map(String::as_str).collect::<Vec<_>>().join(",");
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let root = source.split("/collections").next().unwrap_or(source);
    let items: Vec<Value> = asking
        .ask(&format!("{root}/items?itemKey={keys}"))?
        .json()?;
    let names = items.iter().map(|one| {
        let title = word(one, "/data/title");
        let note = one["data"]["note"].as_str().unwrap_or_default();
        let name = if title.is_empty() { plain(note) } else { title };
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        name.chars().take(MOST_WORDS).collect::<String>()
    });
    Ok(names.filter(|name| !name.is_empty()).collect())
}

pub fn bring(held: &Held, chosen: &Chosen) -> Result<Answer> {
    allowed()?;
    if !is_source(&chosen.source) {
        return Err(Error::not_found());
    }
    let mut asking = Asking::mine()?;
    db::save()?;
    let found = read(&mut asking, &chosen.source)?;
    let names = named(&mut asking, &chosen.source, &found.without).unwrap_or_default();
    remember(held.project.id, chosen)?;
    let whole = joined(&found.entries);
    let blob = blobs::store(FILE, "text/x-bibtex", whole.as_bytes())?;
    data(&Came {
        fresh: taking::fresh(held.project.id, "", vec![blob])?,
        missing: found.without.len(),
        names,
    })
}

fn remember(project: Id, chosen: &Chosen) -> Result<()> {
    statement(
        "INSERT INTO library (project, source, name, at) VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant, project)
         DO UPDATE SET source = excluded.source, name = excluded.name, at = excluded.at",
    )
    .bind(project)
    .bind(chosen.source.clone())
    .bind(chosen.name.chars().take(MOST_NAME).collect::<String>())
    .bind(Timestamp::now())
    .execute()
    .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_key_stands_only_once() {
        let pages = [
            "\n@book{sea,\n\ttitle = {A}\n}\n".to_owned(),
            "@book{sea,\n\ttitle = {B}\n}".to_owned(),
        ];
        let whole = joined(&pages);
        assert_eq!(
            whole,
            "@book{sea,\n\ttitle = {A}\n}\n\n@book{sea-2,\n\ttitle = {B}\n}\n\n"
        );
    }

    #[test]
    fn a_note_is_named_by_its_words() {
        assert_eq!(plain("<p>a &amp;lt; <b>b</b></p>"), "a &lt; b");
        assert_eq!(plain("a <b"), "a ");
    }
}
