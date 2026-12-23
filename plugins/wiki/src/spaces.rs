use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::{Speaker, refuse};
use crate::starters::{Starter, starter_pages};
use crate::tables::{NewSpace, Space, WikiPage};
use crate::{index, jobs, pages};

pub const COLOUR: &str = "#1a73e8";
const MOST_NAME: usize = 120;
const MOST_DESCRIPTION: usize = 2000;
const MOST_KEY: usize = 32;

#[data]
pub struct SpaceInput {
    #[serde(default)]
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub emoji: String,
    #[serde(default)]
    pub colour: String,
    #[serde(default)]
    pub default_role: Option<Role>,
    #[serde(default)]
    pub starter: Starter,
    #[serde(default)]
    pub language: String,
}

pub fn clean_key(raw: &str) -> Result<String> {
    let key = raw.trim().to_uppercase();
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let is_valid = !key.is_empty()
        && key.len() <= MOST_KEY
        && key.chars().all(allowed)
        && !key.starts_with(['_', '-']);
    if is_valid {
        return Ok(key);
    }
    Err(refuse(
        "Use letters, digits, - and _ for the key",
        "Nimm für das Kürzel Buchstaben, Ziffern, - und _",
    ))
}

fn clean_colour(raw: &str) -> Result<String> {
    if raw.is_empty() {
        return Ok(COLOUR.to_owned());
    }
    let is_valid = raw.len() == 7
        && raw.starts_with('#')
        && raw.chars().skip(1).all(|c| c.is_ascii_hexdigit());
    if is_valid {
        return Ok(raw.to_owned());
    }
    Err(refuse(
        "Use a colour like #1a73e8",
        "Nimm eine Farbe wie #1a73e8",
    ))
}

fn check(input: &SpaceInput) -> Result<()> {
    let length = input.name.trim().chars().count();
    if length == 0 || length > MOST_NAME {
        return Err(refuse(
            "A space needs a name of at most 120 characters",
            "Ein Bereich braucht einen Namen mit höchstens 120 Zeichen",
        ));
    }
    if input.description.chars().count() > MOST_DESCRIPTION {
        return Err(refuse(
            "Use at most 2000 characters for the description",
            "Nimm höchstens 2000 Zeichen für die Beschreibung",
        ));
    }
    if input.emoji.chars().count() > 8 {
        return Err(refuse("Use one emoji", "Nimm ein Emoji"));
    }
    if input.default_role == Some(Role::Admin) {
        return Err(refuse(
            "Not everyone can be an admin",
            "Nicht alle können verwalten",
        ));
    }
    Ok(())
}

fn key_is_taken(key: &str) -> Result<bool> {
    Ok(Space::query().filter(Space::KEY.eq(key)).count()? > 0)
}

pub fn create(actor: &Speaker, input: &SpaceInput) -> Result<Space> {
    check(input)?;
    let key = clean_key(&input.key)?;
    if key_is_taken(&key)? {
        return Err(refuse(
            "Another space already has this key",
            "Ein anderer Bereich hat dieses Kürzel schon",
        ));
    }
    let space = Space::insert(NewSpace {
        key,
        name: input.name.trim().to_owned(),
        description: input.description.trim().to_owned(),
        emoji: input.emoji.trim().to_owned(),
        colour: clean_colour(&input.colour)?,
        kind: "team".to_owned(),
        owner: actor.id.clone(),
        home_page: None,
        archived_at: None,
        created_at: Timestamp::now(),
    })?;
    finish(actor, space, input.starter, input.default_role)
}

pub fn personal(actor: &Speaker) -> Result<Space> {
    let key = format!("~{}", actor.id);
    let existing = Space::query().filter(Space::KEY.eq(key.clone())).first()?;
    if let Some(space) = existing {
        return Ok(space);
    }
    let space = Space::insert(NewSpace {
        key,
        name: actor.name.clone(),
        description: String::new(),
        emoji: "🏠".to_owned(),
        colour: "#5f6368".to_owned(),
        kind: "personal".to_owned(),
        owner: actor.id.clone(),
        home_page: None,
        archived_at: None,
        created_at: Timestamp::now(),
    })?;
    finish(actor, space, Starter::Blank, None)
}

fn finish(
    actor: &Speaker,
    space: Space,
    starter: Starter,
    everyone: Option<Role>,
) -> Result<Space> {
    let german = actor.is_german();
    let owner = Grantee::User(actor.id.clone());
    let mut shares = vec![(owner, Role::Admin.actions())];
    shares.extend(everyone.map(|role| (Grantee::Everyone, role.actions())));
    Space::item(space.id).register_shared(&shares)?;
    let mut home = None;
    let mut made = Vec::new();
    for page in starter_pages(starter, german) {
        let parent = home.filter(|_| page.child);
        let place = pages::Place {
            space: space.id,
            parent,
        };
        let look = pages::Look {
            title: &page.title,
            emoji: &page.emoji,
        };
        let id = pages::insert_published(&actor.id, place, look, &page.doc)?;
        home = home.or(Some(id));
        made.push(id);
    }
    index::refresh(&made)?;
    Space {
        home_page: home.map(Id::get),
        ..space
    }
    .update()
}

pub fn update(access: &Access, id: Id, input: &SpaceInput) -> Result<Space> {
    access.require_space(id, Role::Admin)?;
    check(input)?;
    let space = Space::get(id)?;
    Space {
        name: input.name.trim().to_owned(),
        description: input.description.trim().to_owned(),
        emoji: input.emoji.trim().to_owned(),
        colour: clean_colour(&input.colour)?,
        ..space
    }
    .update()
}

pub fn archive(access: &Access, id: Id, archived: bool) -> Result<()> {
    access.require_space(id, Role::Admin)?;
    let space = Space::get(id)?;
    Space {
        archived_at: archived.then(Timestamp::now),
        ..space
    }
    .update()?;
    jobs::work::INDEX_SPACE
        .key(id.to_string())
        .enqueue(&jobs::SpaceWork {
            space: id,
            after: 0,
        })
}

pub fn set_home(access: &Access, page: Id) -> Result<Id> {
    let found = access.editable(page)?;
    access.require_space(found.page.space, Role::Admin)?;
    if found.page.is_post {
        return Err(refuse(
            "A post in the blog cannot be the home page",
            "Ein Blogbeitrag kann nicht die Startseite sein",
        ));
    }
    if found.page.published.is_none() {
        return Err(refuse(
            "Publish the page first",
            "Veröffentliche die Seite zuerst",
        ));
    }
    let space = Space::get(found.page.space)?;
    Space {
        home_page: Some(page.get()),
        ..space
    }
    .update()?;
    Ok(found.page.space)
}

const MOST_DELETED: usize = 2000;

pub fn delete(access: &Access, id: Id, key: &str) -> Result<()> {
    access.require_space(id, Role::Admin)?;
    let space = Space::get(id)?;
    if space.archived_at.is_none() {
        return Err(refuse(
            "Archive the space before you delete it",
            "Archiviere den Bereich, bevor du ihn löschst",
        ));
    }
    if key.trim() != space.key {
        return Err(refuse(
            "Type the key of the space to delete it",
            "Gib das Kürzel des Bereichs ein, um ihn zu löschen",
        ));
    }
    let pages: Vec<(Id,)> = statement("SELECT id FROM wiki_page WHERE space = $1 LIMIT 5000")
        .bind(id)
        .rows()?;
    if pages.len() > MOST_DELETED {
        return Err(refuse(
            "This space has more than 2,000 pages. Delete some pages for good first",
            "Dieser Bereich hat mehr als 2.000 Seiten. Lösche zuerst einige endgültig",
        ));
    }
    let ids: Vec<Id> = pages.into_iter().map(|(page,)| page).collect();
    crate::attachments::release_of(&ids)?;
    crate::transfer::forget_space(id)?;
    let lent = crate::templates::files::of_space(id)?;
    Space::delete(id)?;
    crate::attachments::release_if_unused(lent)?;
    index::refresh(&ids)?;
    Space::item(id).unregister()
}

pub fn home_of(space: &Space) -> Result<Option<WikiPage>> {
    let Some(home) = space.home_page else {
        return Ok(None);
    };
    let found = WikiPage::find(home.into())?;
    Ok(found.filter(|page| page.state == "current" && page.space == space.id))
}
