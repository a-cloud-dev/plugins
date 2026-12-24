use acloud::db::statement;
use acloud::prelude::*;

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
           categories, density, binned_at, token, swept, index_token, index_place, indexed_all,
           notices)
         VALUES ($1, 10, 'none', 'list', false, true, 'tabs',
           'promotions,social,updates', 'normal', 0, '', 0, '', '', false, 'main') ON CONFLICT DO NOTHING",
    )
    .bind(person.to_owned())
    .execute()?;
    let found = find(person)?.ok_or_else(Error::not_found)?;
    if made == 1 {
        Preference::item(found.id).register()?;
    }
    Ok(found)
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
           previews = $6, layout = $7, categories = $8, density = $9, notices = $10 WHERE id = $1",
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
    .execute()?;
    Ok(())
}

pub fn keep_sorted(row: &Preference, token: &str, swept: i64) -> Result<bool> {
    let changed = statement(
        "UPDATE preference SET token = $2, swept = greatest(swept, $3)
         WHERE id = $1 AND token = $4",
    )
    .bind(row.id)
    .bind(token.to_owned())
    .bind(swept)
    .bind(row.token.clone())
    .execute()?;
    Ok(changed == 1)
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

pub fn keep_binned(id: Id, now: Timestamp) -> Result<()> {
    statement("UPDATE preference SET binned_at = $2 WHERE id = $1")
        .bind(id)
        .bind(now.unix_seconds())
        .execute()?;
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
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
        "DELETE FROM binned WHERE person = $1",
        "DELETE FROM lesson WHERE person = $1",
        "DELETE FROM weight WHERE person = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(())
}
