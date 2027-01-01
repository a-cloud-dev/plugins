use acloud::db::statement;
use acloud::prelude::*;
use acloud::{ErrorKind, log};

use crate::category;
use crate::language::refuse;
use crate::notices;
use crate::tables::Preference;

const UNDO_CHOICES: [i32; 5] = [5, 10, 20, 30, 60];
const PANES: [&str; 3] = ["none", "right", "below"];
const LAYOUTS: [&str; 4] = ["tabs", "priority", "unread", "starred"];
const DENSITIES: [&str; 3] = ["roomy", "normal", "compact"];
const AFTER: [&str; 2] = ["list", "next"];

#[data]
#[derive(Clone)]
pub struct Prefs {
    pub undo_seconds: i32,
    pub pane: String,
    pub after: String,
    pub reply_all: bool,
    pub previews: bool,
    pub layout: String,
    pub categories: Vec<String>,
    pub density: String,
    pub notices: String,
    pub reminders: bool,
}

impl Prefs {
    pub fn tabs(&self) -> &[String] {
        match self.layout.as_str() {
            "tabs" => &self.categories,
            _ => &[],
        }
    }
}

impl From<&Preference> for Prefs {
    fn from(row: &Preference) -> Self {
        Self {
            undo_seconds: row.undo_seconds,
            pane: row.pane.clone(),
            after: row.after.clone(),
            reply_all: row.reply_all,
            previews: row.previews,
            layout: row.layout.clone(),
            categories: chosen(&row.categories),
            density: row.density.clone(),
            notices: row.notices.clone(),
            reminders: row.reminders,
        }
    }
}

fn chosen(names: &str) -> Vec<String> {
    let known = names.split(',').filter(|name| category::ALL.contains(name));
    known.map(str::to_owned).collect()
}

pub fn find(person: &str) -> Result<Option<Preference>> {
    Preference::query()
        .filter(Preference::PERSON.eq(person.to_owned()))
        .first()
}

pub fn load(person: &str) -> Result<Preference> {
    if let Some(found) = find(person)? {
        return Ok(found);
    }
    let made = statement(
        "INSERT INTO preference (person, undo_seconds, pane, after, reply_all, previews, layout,
           categories, density, index_token, index_place, indexed_all, told,
           notices, reminders)
         VALUES ($1, 10, 'none', 'list', false, true, 'tabs',
           'promotions,social,updates', 'normal', '', '', false, 0, 'main', true) ON CONFLICT DO NOTHING",
    )
    .bind(person.to_owned())
    .execute()?;
    let found = find(person)?.ok_or_else(Error::not_found)?;
    if made == 1 {
        Preference::item(found.id).register()?;
    }
    Ok(found)
}

const ASIDE: &str = "gone:";

fn let_go(id: Id) -> Result<()> {
    Preference::delete(id)?;
    acloud::db::save()?;
    match Preference::item(id).unregister() {
        Err(why)
            if matches!(
                why.kind(),
                ErrorKind::NotFound | ErrorKind::Denied | ErrorKind::Conflict
            ) =>
        {
            log::warn!("the settings {id} stay registered: {}", why.message());
            Ok(())
        }
        done => done,
    }
}

pub fn set_aside(person: &str) -> Result<()> {
    statement("UPDATE preference SET person = $2 WHERE person = $1")
        .bind(person.to_owned())
        .bind(format!("{ASIDE}{person}"))
        .execute()
        .map(drop)
}

pub fn drop_aside(id: Id) -> Result<()> {
    statement("DELETE FROM preference WHERE id = $1 AND starts_with(person, $2)")
        .bind(id)
        .bind(ASIDE.to_owned())
        .execute()
        .map(drop)
}

pub fn let_go_of_aside() -> Result<()> {
    let aside: Vec<(Id,)> =
        statement("SELECT id FROM preference WHERE starts_with(person, $1) LIMIT 1000")
            .bind(ASIDE.to_owned())
            .rows()?;
    if aside.is_empty() {
        return Ok(());
    }
    let held = acloud::sharing::accessible(<Preference as Table>::NAME, "view")?;
    let is_mine = |id: &Id| held.iter().any(|one| one.id == id.to_string());
    let mut mine = aside.into_iter().map(|(id,)| id).filter(is_mine);
    mine.try_for_each(let_go)
}

pub fn save(person: &str, prefs: Prefs) -> Result<()> {
    let known = PANES.contains(&prefs.pane.as_str())
        && AFTER.contains(&prefs.after.as_str())
        && LAYOUTS.contains(&prefs.layout.as_str())
        && notices::CHOICES.contains(&prefs.notices.as_str())
        && DENSITIES.contains(&prefs.density.as_str())
        && prefs
            .categories
            .iter()
            .all(|name| category::ALL.contains(&name.as_str()))
        && UNDO_CHOICES.contains(&prefs.undo_seconds);
    if !known {
        return Err(refuse(
            "This setting is not known.",
            "Diese Einstellung ist nicht bekannt.",
        ));
    }
    let row = load(person)?;
    statement(
        "UPDATE preference SET undo_seconds = $2, pane = $3, after = $4, reply_all = $5,
           previews = $6, layout = $7, categories = $8, density = $9, notices = $10,
           reminders = $11 WHERE id = $1",
    )
    .bind(row.id)
    .bind(prefs.undo_seconds)
    .bind(prefs.pane)
    .bind(prefs.after)
    .bind(prefs.reply_all)
    .bind(prefs.previews)
    .bind(prefs.layout)
    .bind(prefs.categories.join(","))
    .bind(prefs.density)
    .bind(prefs.notices)
    .bind(prefs.reminders)
    .execute()?;
    Ok(())
}

pub fn keep_told(id: Id, letter: i64) -> Result<()> {
    statement("UPDATE preference SET told = $2 WHERE id = $1")
        .bind(id)
        .bind(letter)
        .execute()?;
    Ok(())
}

pub fn keep_indexed(id: Id, token: &str, place: &str, complete: bool) -> Result<()> {
    statement(
        "UPDATE preference SET index_token = $2, index_place = $3, indexed_all = $4 WHERE id = $1",
    )
    .bind(id)
    .bind(token.to_owned())
    .bind(place.to_owned())
    .bind(complete)
    .execute()?;
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    crate::import::forget(person)?;
    for text in [
        "DELETE FROM preference WHERE person = $1",
        "DELETE FROM label WHERE person = $1",
        "DELETE FROM snooze WHERE person = $1",
        "DELETE FROM mute WHERE person = $1",
        "DELETE FROM outgoing WHERE person = $1",
        "DELETE FROM writing WHERE person = $1",
        "DELETE FROM template WHERE person = $1",
        "DELETE FROM signature WHERE person = $1",
        "DELETE FROM filter WHERE person = $1",
        "DELETE FROM sender WHERE person = $1",
        "DELETE FROM subscription WHERE person = $1",
        "DELETE FROM farewell WHERE person = $1",
        "DELETE FROM destination WHERE person = $1",
        "DELETE FROM lesson WHERE person = $1",
        "DELETE FROM weight WHERE person = $1",
        "DELETE FROM searched WHERE person = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(())
}
