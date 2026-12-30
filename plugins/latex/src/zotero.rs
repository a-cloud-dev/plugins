use std::collections::BTreeSet;
use std::time::Duration;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::db::{self, statement};
use acloud::fetch::{self, Reply};
use acloud::prelude::*;
use acloud::secrets;
use acloud::serde_json::Value;

use crate::access::Held;
use crate::doi;
use crate::language::refuse;
use crate::sources;
use crate::tables::Library;

const SERVER: &str = "api.zotero.org";
const PATIENCE: Duration = Duration::from_secs(20);
const PER_PAGE: usize = 100;
const MOST_ASKED: usize = 25;
const MOST_ENTRIES: usize = 1500;
const MOST_NAME: usize = 200;
const FILE: &str = "zotero.bib";

#[data]
pub struct Shelf {
    pub source: String,
    pub name: String,
    pub inside: bool,
}

#[data]
#[derive(Default)]
pub struct Shelves {
    pub has_key: bool,
    pub is_refused: bool,
    pub is_cut: bool,
    pub source: String,
    pub name: String,
    pub at: Option<Timestamp>,
    pub shelves: Vec<Shelf>,
}

#[data]
pub struct ZoteroKey {
    pub key: String,
}

#[data]
pub struct Chosen {
    pub source: String,
    pub name: String,
}

fn allowed() -> Result<()> {
    match doi::has_zotero()? {
        true => Ok(()),
        false => Err(refuse(
            "The administrator has not allowed this",
            "Das ist von der Verwaltung nicht erlaubt",
        )),
    }
}

fn is_source(source: &str) -> bool {
    let parts: Vec<&str> = source.split('/').collect();
    let is_number =
        |one: &str| (1..=12).contains(&one.len()) && one.bytes().all(|b| b.is_ascii_digit());
    let is_shelf = |one: &str| one.len() == 8 && one.bytes().all(|b| b.is_ascii_alphanumeric());
    match parts.as_slice() {
        ["users" | "groups", number] => is_number(number),
        ["users" | "groups", number, "collections", shelf] => is_number(number) && is_shelf(shelf),
        _ => false,
    }
}

struct Asking {
    key: String,
    is_refused: bool,
    left: usize,
}

impl Asking {
    fn mine() -> Result<Self> {
        let whose: String = me()?
            .id
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect();
        Ok(Self {
            key: format!("zotero:{whose}"),
            is_refused: false,
            left: MOST_ASKED,
        })
    }

    fn ask(&mut self, path: &str) -> Result<Reply> {
        self.left = self.left.saturating_sub(1);
        let reply = fetch::get(format!("https://{SERVER}/{path}"))
            .header("zotero-api-version", "3")
            .bearer(&self.key)
            .timeout(PATIENCE)
            .send();
        let reply = reply.map_err(|_| {
            refuse(
                "Zotero does not answer. Try again later",
                "Zotero antwortet nicht. Versuch es später noch einmal",
            )
        })?;
        self.is_refused = matches!(reply.status, 401 | 403);
        match reply.status {
            200..=299 => Ok(reply),
            401 | 403 => Err(refuse(
                "Zotero does not allow this with your key",
                "Zotero erlaubt das mit deinem Schlüssel nicht",
            )),
            404 => Err(refuse(
                "This list is no longer there in Zotero",
                "Diese Liste gibt es in Zotero nicht mehr",
            )),
            _ => Err(refuse(
                "Zotero cannot answer at the moment. Try again later",
                "Zotero kann gerade nicht antworten. Versuch es später noch einmal",
            )),
        }
    }

    fn person(&mut self) -> Result<String> {
        let found: Value = self.ask("keys/current")?.json()?;
        let person = found["userID"].as_u64().map(|id| format!("users/{id}"));
        self.is_refused = person.is_none();
        person.ok_or_else(|| {
            refuse(
                "Zotero does not accept this key",
                "Zotero nimmt diesen Schlüssel nicht an",
            )
        })
    }

    fn all(&mut self, path: &str, is_cut: &mut bool) -> Result<Vec<Value>> {
        let mut found = Vec::new();
        loop {
            if self.left == 0 {
                *is_cut = true;
                return Ok(found);
            }
            let start = found.len();
            let reply = self.ask(&format!("{path}?limit={PER_PAGE}&start={start}"))?;
            let page: Vec<Value> = reply.json()?;
            let count = page.len();
            found.extend(page);
            if count < PER_PAGE {
                return Ok(found);
            }
        }
    }
}

fn word(value: &Value, at: &str) -> String {
    let found = value.pointer(at).and_then(Value::as_str);
    found.unwrap_or_default().chars().take(MOST_NAME).collect()
}

fn listed(asking: &mut Asking, told: &mut Shelves) -> Result<()> {
    let person = asking.person()?;
    let groups = asking.all(&format!("{person}/groups"), &mut told.is_cut)?;
    let mut roots = vec![(person, String::new())];
    for group in &groups {
        if let Some(id) = group["id"].as_u64() {
            roots.push((format!("groups/{id}"), word(group, "/data/name")));
        }
    }
    for (root, name) in roots {
        if asking.left == 0 {
            told.is_cut = true;
            break;
        }
        let asked = asking.all(&format!("{root}/collections"), &mut told.is_cut);
        if asking.is_refused && root.starts_with("groups/") {
            asking.is_refused = false;
            continue;
        }
        let inside = asked?;
        told.shelves.push(Shelf {
            source: root.clone(),
            name,
            inside: false,
        });
        let mut inside: Vec<Shelf> = inside
            .iter()
            .map(|one| Shelf {
                source: format!("{root}/collections/{}", word(one, "/key")),
                name: word(one, "/data/name"),
                inside: true,
            })
            .filter(|one| is_source(&one.source))
            .collect();
        inside.sort_by_key(|one| one.name.to_lowercase());
        told.shelves.extend(inside);
    }
    Ok(())
}

pub fn shown(held: &Held) -> Result<Shelves> {
    allowed()?;
    let mut asking = Asking::mine()?;
    let library = Library::query()
        .filter(Library::PROJECT.eq(held.project.id))
        .first()?;
    let mut told = Shelves {
        has_key: secrets::is_set(&asking.key)?,
        ..Shelves::default()
    };
    if let Some(library) = library {
        told.source = library.source;
        told.name = library.name;
        told.at = Some(library.at);
    }
    db::save()?;
    if told.has_key {
        match listed(&mut asking, &mut told) {
            Ok(()) => {}
            Err(_) if asking.is_refused => told.is_refused = true,
            Err(error) => return Err(error),
        }
    }
    Ok(told)
}

fn keep(name: &str, key: &str) -> Result<()> {
    secrets::set_mine(name, key.trim(), SERVER).map_err(|error| match error.kind() {
        ErrorKind::Invalid => refuse(
            "This is not a key: it is one line without spaces",
            "Das ist kein Schlüssel: Er ist eine Zeile ohne Leerzeichen",
        ),
        _ => error,
    })
}

fn drop_key(name: &str) -> Result<()> {
    match secrets::is_set(name)? {
        true => secrets::remove(name),
        false => Ok(()),
    }
}

pub fn write_key(_: &Held, key: &str) -> Result<()> {
    allowed()?;
    let kept = Asking::mine()?;
    if key.trim().is_empty() {
        return drop_key(&kept.key);
    }
    let mut trial = Asking {
        key: format!("{}:new", kept.key),
        is_refused: false,
        left: 1,
    };
    let asked = keep(&trial.key, key)
        .and_then(|()| db::save())
        .and_then(|()| trial.person());
    drop_key(&trial.key)?;
    if asked.is_ok() {
        keep(&kept.key, key)?;
    }
    db::save()?;
    asked.map(drop)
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

pub fn fetched(held: &Held, chosen: &Chosen) -> Result<Blob> {
    allowed()?;
    if !is_source(&chosen.source) {
        return Err(Error::not_found());
    }
    let mut asking = Asking::mine()?;
    db::save()?;
    let mut pages = Vec::new();
    for start in (0..MOST_ENTRIES).step_by(PER_PAGE) {
        let reply = asking.ask(&format!(
            "{}/items/top?format=bibtex&sort=dateAdded&direction=asc&limit={PER_PAGE}&start={start}",
            chosen.source
        ))?;
        let total = reply
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("total-results"));
        let total: Option<usize> = total.and_then(|(_, total)| total.parse().ok());
        if total.is_some_and(|total| total > MOST_ENTRIES) {
            return Err(too_many());
        }
        let page = reply.text()?;
        let is_last = match total {
            Some(total) => start + PER_PAGE >= total,
            None => page.trim().is_empty(),
        };
        pages.push(page);
        if is_last {
            break;
        }
    }
    remember(held.project.id, chosen)?;
    blobs::store(FILE, "text/x-bibtex", joined(&pages).as_bytes())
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
    fn only_a_list_of_zotero_is_asked_for() {
        assert!(is_source("users/12"));
        assert!(is_source("groups/729/collections/XX99JMW8"));
        for bad in [
            "",
            "users/",
            "users/1/items",
            "keys/current",
            "users/1/collections/../..",
            "groups/1?x=1",
            "users/1/collections/XX99JMW8/x",
        ] {
            assert!(!is_source(bad), "{bad}");
        }
    }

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
}
