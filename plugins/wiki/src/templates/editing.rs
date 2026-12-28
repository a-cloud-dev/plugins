use std::hash::{DefaultHasher, Hash, Hasher};

use acloud::blobs::Blob;
use acloud::pages::{Answer, invalid, redirect};
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{TemplateInput, clean, files, in_space, sharing};
use crate::access::{Access, Role};
use crate::document;
use crate::frame::Frame;
use crate::language::refuse;
use crate::tables::{NewTemplate, Space, Template};
use crate::views::{ShownPicture, pictures, with_files};

#[data]
pub struct TextInput {
    #[serde(flatten)]
    pub about: TemplateInput,
    pub emoji: String,
    pub doc: Value,
    #[serde(default)]
    pub seen: String,
    #[serde(default)]
    pub force: bool,
}

#[acloud::view]
pub struct EditTemplate {
    pub frame: Frame,
    pub me: String,
    pub id: Option<Id>,
    pub title: String,
    pub emoji: String,
    pub description: String,
    pub doc: Value,
    pub seen: String,
    pub images: Vec<ShownPicture>,
}

fn sign(one: &Template) -> String {
    let mut hasher = DefaultHasher::new();
    (
        &one.title,
        &one.emoji,
        &one.description,
        one.doc.0.to_string(),
    )
        .hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

pub fn show_new(access: &Access, space: &Space) -> Result<Answer> {
    access.require_open_space(space.id, Role::Edit)?;
    acloud::pages::show(&EditTemplate {
        frame: Frame::in_space(access, space)?,
        me: access.me().to_owned(),
        id: None,
        title: String::new(),
        emoji: String::new(),
        description: String::new(),
        doc: document::blank(),
        seen: String::new(),
        images: Vec::new(),
    })
}

pub fn show_one(access: &Access, space: &Space, id: Id) -> Result<Answer> {
    access.require_open_space(space.id, Role::Edit)?;
    let found = in_space(space.id, id)?;
    sharing::require_change(access, &found)?;
    let held = files::of(id)?;
    let answer = acloud::pages::show(&EditTemplate {
        frame: Frame::in_space(access, space)?,
        me: access.me().to_owned(),
        id: Some(id),
        seen: sign(&found),
        title: found.title,
        emoji: found.emoji,
        description: found.description,
        doc: found.doc.0,
        images: pictures(&held),
    })?;
    with_files(answer, &held, false)
}

fn emoji_of(input: &TextInput) -> Result<String> {
    let emoji = input.emoji.trim();
    if emoji.chars().count() > 8 {
        return Err(refuse("Use one emoji", "Nimm ein Emoji"));
    }
    Ok(emoji.to_owned())
}

pub fn create(access: &Access, space: &Space, input: TextInput, new: &[Blob]) -> Result<Answer> {
    access.require_open_space(space.id, Role::Edit)?;
    let (title, description) = clean(&input.about)?;
    let emoji = emoji_of(&input)?;
    document::check(&input.doc)?;
    let made = Template::insert(NewTemplate {
        space: space.id,
        owner: access.me().to_owned(),
        title,
        emoji,
        description,
        doc: Json(input.doc.clone()),
        created_at: Timestamp::now(),
        labels: None,
        shared_at: None,
    })?;
    files::settle(access, made.id, (&input.doc, new))?;
    Ok(redirect(format!(
        "/spaces/{}/settings?part=templates",
        space.key
    )))
}

pub fn change(
    access: &Access,
    (space, id): (&Space, Id),
    input: TextInput,
    new: &[Blob],
) -> Result<Answer> {
    access.require_open_space(space.id, Role::Edit)?;
    let (title, description) = clean(&input.about)?;
    let emoji = emoji_of(&input)?;
    document::check(&input.doc)?;
    let found = in_space(space.id, id)?;
    sharing::require_change(access, &found)?;
    if !input.force && input.seen != sign(&found) {
        return Ok(invalid("newer", "-"));
    }
    Template {
        title,
        emoji,
        description,
        doc: Json(input.doc.clone()),
        ..found
    }
    .update()?;
    files::settle(access, id, (&input.doc, new))?;
    Ok(redirect(format!(
        "/spaces/{}/settings?part=templates",
        space.key
    )))
}
