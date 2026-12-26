use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::gaps::Values;
use crate::language::refuse;
use crate::tables::{Draft, NewDraft, NewWikiPage, WikiPage};
use crate::{
    attachments, blog, covers, document, drafts, guards, rooms, social, templates, together,
    versions,
};

const MOST_TITLE: usize = 250;
#[derive(Clone, Copy)]
pub struct Place {
    pub space: Id,
    pub parent: Option<Id>,
}

#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub title: &'a str,
    pub emoji: &'a str,
}

#[data]
pub struct PageInput {
    pub space: Id,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub template: String,
    #[serde(default)]
    pub post: bool,
}

pub fn clean_title(title: &str) -> Result<String> {
    let title = title.trim();
    if title.chars().count() > MOST_TITLE {
        return Err(refuse(
            "Use at most 250 characters for the title",
            "Nimm höchstens 250 Zeichen für den Titel",
        ));
    }
    Ok(title.to_owned())
}

fn next_position(place: Place) -> Result<i64> {
    let found: Option<(i64,)> = statement(
        "SELECT coalesce(max(position), 0) + 10 FROM wiki_page WHERE space = $1 AND parent IS NOT DISTINCT FROM $2",
    )
    .bind(place.space)
    .bind(place.parent)
    .one()?;
    Ok(found.map_or(10, |(position,)| position))
}

pub fn insert(person: &str, place: Place, look: Look) -> Result<WikiPage> {
    let page = WikiPage::insert(NewWikiPage {
        space: place.space,
        parent: place.parent,
        position: next_position(place)?,
        title: look.title.to_owned(),
        emoji: look.emoji.to_owned(),
        cover: String::new(),
        owner: person.to_owned(),
        state: "current".to_owned(),
        state_at: None,
        published: None,
        excerpt: String::new(),
        editor: None,
        edited_at: None,
        created_at: Timestamp::now(),
        is_post: false,
        cover_at: None,
        posted_at: None,
    })?;
    if place.parent.is_some() {
        guards::rebuild(page.id)?;
    }
    Ok(page)
}

pub fn insert_published(person: &str, place: Place, look: Look, doc: &Value) -> Result<Id> {
    let page = insert(person, place, look)?;
    versions::write(&page, versions::Authors::only(person), look.title, doc, "")?;
    Ok(page.id)
}

pub fn require_place(access: &Access, place: Place) -> Result<()> {
    access.require_open_space(place.space, Role::Edit)?;
    let Some(parent) = place.parent else {
        return Ok(());
    };
    let found = access.editable(parent)?;
    if found.page.is_post {
        return Err(refuse(
            "A post in the blog has no pages below it",
            "Ein Blogbeitrag hat keine Unterseiten",
        ));
    }
    if found.page.space == place.space {
        return Ok(());
    }
    Err(refuse(
        "The parent page is in another space",
        "Die übergeordnete Seite liegt in einem anderen Bereich",
    ))
}

pub fn create(access: &Access, input: &PageInput) -> Result<Id> {
    let place = Place {
        space: input.space,
        parent: input.parent,
    };
    require_place(access, place)?;
    let title = clean_title(&input.title)?;
    let template = templates::load(access, input.space, &input.template)?;
    let title = if title.is_empty() {
        template.title
    } else {
        title
    };
    let look = Look {
        title: &title,
        emoji: &template.emoji,
    };
    let page = insert(access.me(), place, look)?;
    if input.post {
        blog::make(&page, None)?;
    }
    social::add_labels(page.id, &template.labels)?;
    templates::give(&input.template, page.id)?;
    Draft::insert(NewDraft {
        page: page.id,
        person: access.me().to_owned(),
        title,
        doc: Json(template.doc),
        base_number: 0,
        updated_at: Timestamp::now(),
        publish_at: None,
        writers: None,
        discarded_at: None,
    })?;
    Ok(page.id)
}

pub fn use_template(access: &Access, id: Id, (template, values): (&str, &Values)) -> Result<()> {
    let page = access.editable(id)?.page;
    if page.published.is_some() {
        return Err(refuse(
            "Templates are for new pages",
            "Vorlagen sind für neue Seiten",
        ));
    }
    if !together::is_blank(access, &page)? {
        return Err(refuse(
            "There is already text on this page",
            "Auf dieser Seite steht schon etwas",
        ));
    }
    let mut loaded = templates::load(access, page.space, template)?;
    loaded.fill(values);
    social::add_labels(id, &loaded.labels)?;
    templates::give(template, id)?;
    WikiPage {
        emoji: loaded.emoji.clone(),
        ..page
    }
    .update()?;
    drafts::put(id, access.me(), loaded.title, loaded.doc, 0)?;
    rooms::close(id)?;
    crate::live::draft_changed(id)
}

pub fn set_look(access: &Access, id: Id, emoji: &str, cover: &str) -> Result<()> {
    let page = access.editable(id)?.page;
    let space = page.space;
    if emoji.chars().count() > 8 {
        return Err(refuse("Use one emoji", "Nimm ein Emoji"));
    }
    let is_known = cover.is_empty() || cover == covers::NONE || covers::colour_of(cover).is_some();
    if !is_known && !crate::attachments::is_picture_of(id, cover)? {
        return Err(refuse(
            "Pick a picture that is attached to this page",
            "Nimm ein Bild, das an dieser Seite hängt",
        ));
    }
    WikiPage {
        emoji: emoji.trim().to_owned(),
        cover_at: page.cover_at.filter(|_| page.cover == cover),
        cover: cover.to_owned(),
        ..page
    }
    .update()?;
    crate::live::text_changed(id)?;
    crate::live::tree_changed(space)
}

pub fn move_cover(access: &Access, id: Id, at: i32) -> Result<()> {
    let page = access.editable(id)?.page;
    if !(0..=100).contains(&at) {
        return Err(Error::not_found());
    }
    WikiPage {
        cover_at: Some(at),
        ..page
    }
    .update()?;
    crate::live::text_changed(id)
}

pub fn hang_cover(access: &Access, id: Id, files: &[Blob]) -> Result<()> {
    let page = access.editable(id)?.page;
    let [file] = files else {
        return Err(refuse("Choose one picture", "Wähle ein Bild"));
    };
    if !attachments::is_real_picture(file)? {
        return Err(refuse(
            "A cover is a PNG, JPEG, GIF or WebP picture",
            "Ein Titelbild ist ein Bild als PNG, JPEG, GIF oder WebP",
        ));
    }
    let made = attachments::keep(id, access.me(), file)?;
    WikiPage {
        cover: format!("{}{}", attachments::COVER_PREFIX, made.id),
        cover_at: None,
        ..page
    }
    .update()?;
    crate::live::text_changed(id)
}

pub fn blank_if_missing(doc: Option<Value>) -> Value {
    doc.unwrap_or_else(document::blank)
}
