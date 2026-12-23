use acloud::db::statement;
use acloud::prelude::*;

use crate::category;
use crate::language::refuse;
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
        }
    }
}

fn chosen(names: &str) -> Vec<String> {
    let known = names.split(',').filter(|name| category::ALL.contains(name));
    known.map(str::to_owned).collect()
}

fn find(person: &str) -> Result<Option<Preference>> {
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
           categories, density, binned_at, token, swept, index_token, index_place, indexed_all)
         VALUES ($1, 10, 'none', 'list', false, true, 'tabs',
           'promotions,social,updates', 'normal', 0, '', 0, '', '', false) ON CONFLICT DO NOTHING",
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
    Preference {
        undo_seconds: prefs.undo_seconds,
        pane: prefs.pane,
        after: prefs.after,
        reply_all: prefs.reply_all,
        previews: prefs.previews,
        layout: prefs.layout,
        categories: prefs.categories.join(","),
        density: prefs.density,
        ..row
    }
    .update()?;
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
