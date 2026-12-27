use acloud::http::Response;
use acloud_dav::xml::Element;
use acloud_dav::{
    Answer, Call, Change, Changes, Entry, File, Name, Refusal, Results, Saved, Transfer, Tree,
    Value, When,
};

use super::entries::{self, DATA, content_type, is_masked};
use super::{filters, outbox, write};
use crate::store::{self, Access, Head, Object, Role};

pub struct Calendars {
    pub account: String,
}

pub fn open(name: &str) -> Answer<Access> {
    let access = store::open(name)?;
    if access.role.sees_details() {
        return Ok(access);
    }
    Err(Refusal::not_found())
}

fn box_title(name: &str) -> Option<&'static str> {
    match name {
        "inbox" => Some("Inbox"),
        "outbox" => Some("Outbox"),
        _ => None,
    }
}

fn owner_names(shared: &[Access]) -> Answer<Vec<String>> {
    let ids: Vec<String> = shared
        .iter()
        .map(|one| one.calendar.owner.clone())
        .collect();
    let people = if ids.is_empty() {
        Vec::new()
    } else {
        acloud::people(&ids)?
    };
    let name = |id: &String| people.iter().find(|person| person.id == *id);
    Ok(ids
        .iter()
        .map(|id| name(id).map_or_else(String::new, |person| person.name.clone()))
        .collect())
}

/// An event of a listing, with its text and, where masked, its size to be read
/// when asked for.
fn listed(access: &Access, head: &Head) -> Entry {
    let entry = entries::event(head).later(DATA);
    if is_masked(access, head) {
        return entry.later(acloud_dav::names::CONTENT_LENGTH);
    }
    entry
}

impl Calendars {
    fn calendars(&self) -> Answer<Vec<Entry>> {
        store::begin()?;
        let own = store::own()?.into_iter().map(|calendar| Access {
            calendar,
            role: Role::Owner,
            owner_account: None,
        });
        let shared = store::shared()?;
        let seen = shared.into_iter().filter(|one| one.role.sees_details());
        let all: Vec<Access> = own.chain(seen).collect();
        let names = owner_names(&all)?;
        let calendars = all.iter().zip(&names);
        let mut found: Vec<Entry> = calendars
            .map(|(access, name)| entries::calendar(access, &self.account, name))
            .collect();
        found.push(entries::scheduling_box("inbox", "Inbox"));
        found.push(entries::scheduling_box("outbox", "Outbox"));
        Ok(found)
    }

    fn events(&self, folder: &[&str], names: &[&str]) -> Answer<(Access, Vec<Head>)> {
        let [calendar] = folder else {
            return Err(Refusal::not_found());
        };
        let access = open(calendar)?;
        let names: Vec<String> = names.iter().map(|one| (*one).to_owned()).collect();
        let heads = store::named(&access, &names)?;
        Ok((access, heads))
    }
}

fn letters(names: &[&str]) -> Answer<Vec<store::Received>> {
    let all = store::letters()?.into_iter();
    Ok(all
        .filter(|letter| names.contains(&letter.name.as_str()))
        .collect())
}

/// What an object adds to its entry: its text, and its size where the person
/// sees another one.
fn told(object: Object, asked: &[Name]) -> Vec<(String, Name, Value)> {
    let mut found = Vec::new();
    let name = object.head.name;
    if asked.contains(&acloud_dav::names::CONTENT_LENGTH) {
        let size = Value::Number(i64::from(object.head.size));
        found.push((name.clone(), acloud_dav::names::CONTENT_LENGTH, size));
    }
    if asked.contains(&DATA) {
        found.push((name, DATA, Value::Text(object.data)));
    }
    found
}

fn query(access: &Access, question: &Element, results: &mut Results) -> Answer<()> {
    let (kind, range) = filters::read(question)?;
    let (from, to) = range.unwrap_or((i64::MIN, i64::MAX));
    let heads = store::in_range(access, kind.as_deref(), from, to)?;
    let is_open = range.is_none();
    let (unsure, sure): (Vec<_>, Vec<_>) =
        heads.into_iter().partition(|head| head.repeats && !is_open);
    results.push(sure.iter().map(|head| listed(access, head)).collect())?;
    let mut within = Vec::new();
    for object in store::texts(access, unsure)? {
        if !store::between(&object, from, to).is_empty() {
            let entry = entries::event(&object.head);
            within.push(entry.prop(DATA, Value::Text(object.data)));
        }
    }
    results.push(within)
}

impl Tree for Calendars {
    fn folder(&self, path: &[&str]) -> Answer<Entry> {
        match path {
            [] => Ok(entries::home(&self.account)),
            [name] => match box_title(name) {
                Some(title) => Ok(entries::scheduling_box(name, title)),
                None => {
                    let access = open(name)?;
                    let names = owner_names(std::slice::from_ref(&access))?;
                    let owner = names.first().map_or("", String::as_str);
                    Ok(entries::calendar(&access, &self.account, owner))
                }
            },
            _ => Err(Refusal::not_found()),
        }
    }

    fn children(&self, path: &[&str]) -> Answer<Vec<Entry>> {
        match path {
            [] => self.calendars(),
            ["inbox"] => Ok(store::letters()?.iter().map(entries::letter).collect()),
            ["outbox"] => Ok(Vec::new()),
            [name] => {
                let access = open(name)?;
                let heads = store::all(&access)?;
                Ok(heads.iter().map(entries::event).collect())
            }
            _ => Ok(Vec::new()),
        }
    }

    fn several(&self, folder: &[&str], names: &[&str]) -> Answer<Vec<Entry>> {
        match folder {
            ["inbox"] => Ok(letters(names)?.iter().map(entries::letter).collect()),
            ["outbox"] | [] => Ok(Vec::new()),
            _ => {
                let (access, heads) = self.events(folder, names)?;
                Ok(heads.iter().map(|head| listed(&access, head)).collect())
            }
        }
    }

    fn values(
        &self,
        folder: &[&str],
        names: &[&str],
        asked: &[Name],
    ) -> Answer<Vec<(String, Name, Value)>> {
        if folder == ["inbox"] {
            let mut found = Vec::new();
            for letter in letters(names)? {
                let text = store::letter_text(&letter)?;
                found.push((letter.name, DATA, Value::Text(text)));
            }
            return Ok(found);
        }
        let (access, heads) = self.events(folder, names)?;
        let objects = store::texts(&access, heads)?.into_iter();
        Ok(objects.flat_map(|object| told(object, asked)).collect())
    }

    fn get(&self, path: &[&str]) -> Answer<File> {
        match path {
            ["inbox", name] => {
                let letter = store::letter(name)?;
                let text = store::letter_text(&letter)?;
                let kind = entries::letter_type(&letter);
                Ok(File::new(&kind, letter.id.to_string(), text))
            }
            ["outbox", _] => Err(Refusal::not_found()),
            [calendar, event] => {
                let object = store::one(&open(calendar)?, event)?;
                let head = &object.head;
                let file = File::new(&content_type(&head.kind), head.etag(), object.data);
                Ok(file.modified(head.changed))
            }
            [_] => Err(Refusal::not_found()),
            _ => Err(Refusal::not_allowed("Objects live inside a calendar")),
        }
    }

    fn changes(
        &self,
        folder: &[&str],
        since: Option<&str>,
        _most: usize,
    ) -> Answer<Option<Changes>> {
        let [name] = folder else {
            return Err(Refusal::not_allowed("Reports run on a calendar"));
        };
        let access = open(name)?;
        let Ok(since) = since.map_or(Ok(0), str::parse) else {
            return Ok(None);
        };
        let Some(found) = store::since(&access, since)? else {
            return Ok(None);
        };
        Ok(Some(Changes {
            changed: found
                .changed
                .iter()
                .map(|head| listed(&access, head))
                .collect(),
            gone: found.gone,
            token: found.seq.to_string(),
            more: false,
        }))
    }

    fn report(&self, folder: &[&str], question: &Element, results: &mut Results) -> Answer<()> {
        let [name] = folder else {
            return Err(Refusal::not_allowed("Reports run on a calendar"));
        };
        query(&open(name)?, question, results)
    }

    fn put(&self, path: &[&str], body: &[u8], when: When) -> Answer<Saved> {
        write::put(path, body, when)
    }

    fn delete(&self, path: &[&str], when: When) -> Answer<()> {
        write::delete(path, when)
    }

    fn transfer(&self, from: &[&str], to: &[&str], how: Transfer) -> Answer<Saved> {
        write::transfer(from, to, how)
    }

    fn make(&self, method: &str, path: &[&str], changes: &[Change<'_>]) -> Answer<()> {
        write::make(method == "MKCOL", path, changes)
    }

    fn change(&self, path: &[&str], changes: &[Change<'_>]) -> Answer<Vec<bool>> {
        write::change(path, changes)
    }

    fn post(&self, path: &[&str], call: &Call) -> Answer<Response> {
        outbox::post(path, call)
    }
}
