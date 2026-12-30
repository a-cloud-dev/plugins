use std::collections::{BTreeMap, BTreeSet};

use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use sha2::{Digest, Sha256};

use crate::access::Held;
use crate::entries::{self, Holds, Item};
use crate::long::{self, Part, Place};
use crate::people::Names;
use crate::tables::{Kept, NewVersion, Project, Version};
use crate::{anchors, people, remarks, room};

type Row = (Id, i32, String, String, Json<Vec<String>>, Timestamp);

const PAUSE: Duration = Duration::from_secs(5 * 60);
const LONGEST: Duration = Duration::from_secs(15 * 60);
const MOST_LABEL: usize = 120;
const AT_ONCE: i64 = 200;

#[data]
pub struct Moment {
    pub id: Id,
    pub number: i32,
    pub label: String,
    pub reason: String,
    pub people: Vec<String>,
    pub made_at: Timestamp,
}

#[data]
pub struct Late {
    pub path: String,
    pub text: String,
    #[serde(default)]
    pub after: Option<Id>,
    #[serde(default)]
    pub more: bool,
}

const LEFT: &str = "left";
pub const BEFORE: &str = "before";

pub fn hold(project: Id) -> Result<()> {
    let held: Option<(Id,)> = statement("SELECT id FROM project WHERE id = $1 FOR UPDATE")
        .bind(project)
        .one()?;
    held.map(drop).ok_or_else(Error::not_found)
}

fn latest(project: Id) -> Result<Option<Version>> {
    Version::query()
        .filter(Version::PROJECT.eq(project))
        .order_by_desc(Version::NUMBER)
        .first()
}

pub fn digest(body: &str) -> String {
    let digest = Sha256::digest(body.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn content(project: Id, body: &str) -> Result<Id> {
    let digest = digest(body);
    if let Some(id) = content_of(project, &digest)? {
        return Ok(id);
    }
    let mut first = body.to_owned();
    let rest = long::split(&mut first);
    let made: Option<(Id,)> = statement(
        "INSERT INTO content (project, digest, body) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(project)
    .bind(digest.clone())
    .bind(first)
    .one()?;
    if let Some((id,)) = made {
        long::append(Place::Content, id, &rest)?;
        return Ok(id);
    }
    content_of(project, &digest)?.ok_or_else(Error::not_found)
}

fn content_of(project: Id, digest: &str) -> Result<Option<Id>> {
    let found: Option<(Id,)> =
        statement("SELECT id FROM content WHERE project = $1 AND digest = $2")
            .bind(project)
            .bind(digest.to_owned())
            .one()?;
    Ok(found.map(|(id,)| id))
}

fn kept(project: Id) -> Result<Vec<Kept>> {
    let keep = |entry: Item| {
        let content = match entry.kind.as_str() {
            "text" => Some(content(project, &entry.body()?)?),
            _ => None,
        };
        Ok(Kept {
            path: entry.path,
            kind: entry.kind,
            content,
            blob: entry.blob,
            linked: entry.linked,
            media_type: entry.media_type,
            size: entry.size,
        })
    };
    entries::of(project)?.into_iter().map(keep).collect()
}

pub fn keep(project: &Project, reason: &str) -> Result<Id> {
    hold(project.id)?;
    let last = latest(project.id)?;
    let kept = kept(project.id)?;
    if let Some(last) = &last {
        let is_same = last.kept.0 == kept && last.main == project.main;
        if is_same && last.program == project.program {
            statement("UPDATE version SET reason = $2 WHERE id = $1 AND reason = ''")
                .bind(last.id)
                .bind(reason.to_owned())
                .execute()?;
            return Ok(last.id);
        }
    }
    let made = Version::insert(NewVersion {
        project: project.id,
        number: last.map_or(1, |last| last.number + 1),
        label: String::new(),
        reason: reason.to_owned(),
        people: Json(project.writers.0.clone()),
        made_at: project.changed_at,
        main: project.main.clone(),
        program: project.program.clone(),
        kept: Json(kept),
    })?;
    statement("UPDATE project SET writers = $2 WHERE id = $1")
        .bind(project.id)
        .bind(Json(Vec::<String>::new()))
        .execute()?;
    Ok(made.id)
}

pub fn left(held: &Held, input: &Late) -> Result<Option<Id>> {
    let project = held.project.id;
    if let Some(id) = input.after {
        return more_left(held, id, input).map(Some);
    }
    hold(project)?;
    let Some(last) = latest(project)? else {
        return Ok(None);
    };
    let mut kept = last.kept.0.clone();
    let made = Kept {
        path: input.path.clone(),
        kind: "text".to_owned(),
        content: Some(content(project, &input.text)?),
        blob: None,
        linked: None,
        media_type: "text/plain".to_owned(),
        size: i64::try_from(input.text.len())?,
    };
    match kept.iter_mut().find(|kept| kept.path == input.path) {
        Some(kept) if kept.content == made.content && !input.more => return Ok(None),
        Some(kept) => *kept = made,
        None => kept.push(made),
    }
    let version = Version::insert(NewVersion {
        project,
        number: last.number + 1,
        label: String::new(),
        reason: LEFT.to_owned(),
        people: Json(vec![held.me.clone()]),
        made_at: last.made_at,
        main: last.main,
        program: last.program,
        kept: Json(kept),
    })?;
    Ok(Some(version.id))
}

fn more_left(held: &Held, id: Id, input: &Late) -> Result<Id> {
    let project = held.project.id;
    let version = get(project, id)?;
    let mut kept = version.kept.0;
    let found = kept.iter_mut().find(|kept| kept.path == input.path);
    let is_own = version.reason == LEFT && version.people.0 == [held.me.clone()];
    let Some(one) = found.filter(|_| is_own) else {
        return Err(Error::not_found());
    };
    let before = one.content.map(|id| body(project, id)).transpose()?;
    let whole = before.unwrap_or_default() + &input.text;
    one.size = i64::try_from(whole.len())?;
    one.content = Some(content(project, &whole)?);
    statement("UPDATE version SET kept = $2 WHERE id = $1")
        .bind(id)
        .bind(Json(kept))
        .execute()?;
    Ok(id)
}

pub fn before_change(project: &Project) -> Result<()> {
    let now = Timestamp::now();
    let Some(last) = latest(project.id)? else {
        return keep(project, "").map(drop);
    };
    let is_kept = last.made_at >= project.changed_at;
    let is_long = last.made_at < now.minus(LONGEST);
    let is_paused = project.changed_at < now.minus(PAUSE);
    if !is_kept && (is_long || is_paused) {
        keep(project, "")?;
    }
    Ok(())
}

pub fn list(project: Id, before: Option<i32>, named: bool) -> Result<Vec<Moment>> {
    let rows: Vec<Row> = statement(
        "SELECT id, number, label, reason, people, made_at FROM version
         WHERE project = $1 AND number < $2 AND (label <> '' OR NOT $4)
         ORDER BY number DESC LIMIT $3",
    )
    .bind(project)
    .bind(before.unwrap_or(i32::MAX))
    .bind(AT_ONCE)
    .bind(named)
    .rows()?;
    let names = Names::of(rows.iter().flat_map(|row| row.4.0.iter()))?;
    let shown = rows
        .into_iter()
        .map(|(id, number, label, reason, people, made_at)| Moment {
            id,
            number,
            label,
            reason,
            people: people.0.iter().map(|person| names.name(person)).collect(),
            made_at,
        });
    Ok(shown.collect())
}

pub fn get(project: Id, id: Id) -> Result<Version> {
    let found = Version::query().filter(Version::ID.eq(id)).first()?;
    found
        .filter(|version| version.project == project)
        .ok_or_else(Error::not_found)
}

pub fn text(project: Id, version: Id, path: &str, number: i32) -> Result<Part> {
    let version = get(project, version)?;
    let found = version.kept.0.iter().find(|kept| kept.path == path);
    let Some(content) = found.and_then(|kept| kept.content) else {
        return Ok(Part {
            text: String::new(),
            is_last: true,
        });
    };
    part(project, content, number)
}

pub fn body(project: Id, content: Id) -> Result<String> {
    owned(project, content)?;
    long::read(Place::Content, content)
}

fn owned(project: Id, content: Id) -> Result<()> {
    let found: Option<(Id,)> = statement("SELECT id FROM content WHERE project = $1 AND id = $2")
        .bind(project)
        .bind(content)
        .one()?;
    found.map(drop).ok_or_else(Error::not_found)
}

pub fn part(project: Id, content: Id, number: i32) -> Result<Part> {
    owned(project, content)?;
    long::part(Place::Content, content, number)
}

pub fn label(project: &Project, version: Option<Id>, label: &str) -> Result<()> {
    let version = match version {
        Some(version) => get(project.id, version)?.id,
        None => keep(project, "")?,
    };
    let label: String = label.trim().chars().take(MOST_LABEL).collect();
    statement("UPDATE version SET label = $2 WHERE id = $1")
        .bind(version)
        .bind(label)
        .execute()?;
    Ok(())
}

fn holding(project: Id, kept: &Kept) -> Result<Holds> {
    Ok(match (&kept.content, &kept.blob) {
        (Some(content), _) => Holds::Text(body(project, *content)?),
        (None, Some(blob)) => Holds::File(acloud::blobs::get(blob)?),
        (None, None) => match &kept.linked {
            Some(file) => Holds::Link {
                file: file.clone(),
                media_type: kept.media_type.clone(),
            },
            None => Holds::Folder,
        },
    })
}

pub fn restore(project: &Project, version: Id, path: Option<&str>) -> Result<()> {
    let version = get(project.id, version)?;
    let before = keep(project, BEFORE)?;
    if let Some(path) = path {
        let kept = version.kept.0.iter().find(|kept| kept.path == path);
        let kept = kept.ok_or_else(Error::not_found)?;
        put_back(project, kept, entries::at(project.id, path)?)?;
    } else {
        let mut there = BTreeMap::new();
        for entry in entries::of(project.id)? {
            if version.kept.0.iter().any(|kept| kept.path == entry.path) {
                there.insert(entry.path.clone(), entry);
            } else {
                entries::take_out(&entry)?;
            }
        }
        let mut gone = Vec::new();
        let now = get(project.id, before)?.kept.0;
        let now: BTreeMap<&str, &Kept> = now.iter().map(|one| (one.path.as_str(), one)).collect();
        for kept in &version.kept.0 {
            if now.get(kept.path.as_str()) == Some(&kept) {
                continue;
            }
            match there.remove(&kept.path) {
                Some(entry) => put_back(project, kept, Some(entry))?,
                None => gone.push((kept.path.clone(), holding(project.id, kept)?)),
            }
        }
        all_anew(project, gone)?;
        statement("UPDATE project SET main = $2, program = $3 WHERE id = $1")
            .bind(project.id)
            .bind(version.main.clone())
            .bind(version.program.clone())
            .execute()?;
    }
    people::wrote(project.id)?;
    room::start_again(project.id)
}

fn anew(project: &Project, kept: &Kept, holds: Holds) -> Result<()> {
    let entry = entries::add(project, &kept.path, holds)?;
    with_remarks(project, &entry)
}

pub fn all_anew(project: &Project, gone: Vec<(String, Holds)>) -> Result<()> {
    let paths: BTreeSet<String> = gone.iter().map(|(path, _)| path.clone()).collect();
    entries::put_all(project.id, gone)?;
    for path in remarks::parked(project.id)? {
        if paths.contains(&path)
            && let Some(entry) = entries::at(project.id, &path)?
        {
            with_remarks(project, &entry)?;
        }
    }
    Ok(())
}

fn with_remarks(project: &Project, entry: &Item) -> Result<()> {
    remarks::bring_back(entry)?;
    let last: Option<(Option<Id>,)> = statement(
        "SELECT (one ->> 'content')::bigint FROM version, jsonb_array_elements(kept) AS one
         WHERE project = $1 AND one ->> 'path' = $2 ORDER BY number DESC LIMIT 1",
    )
    .bind(project.id)
    .bind(entry.path.clone())
    .one()?;
    match last {
        Some((Some(last),)) if entry.kind == "text" => {
            anchors::follow(entry.id, &body(project.id, last)?, &entry.body()?)
        }
        _ => Ok(()),
    }
}

pub fn put_back(project: &Project, kept: &Kept, entry: Option<Item>) -> Result<()> {
    let holds = holding(project.id, kept)?;
    let Some(entry) = entry else {
        return anew(project, kept, holds);
    };
    let body = match holds {
        Holds::Text(body) => body,
        _ => String::new(),
    };
    if entry.kind == "text" && kept.kind == "text" {
        anchors::follow(entry.id, &entry.body()?, &body)?;
        return long::write(entry.id, &body);
    }
    entries::becomes(&entry, kept)?;
    if kept.kind == "text" {
        long::write(entry.id, &body)?;
    }
    Ok(())
}
