pub mod editing;
pub mod files;
pub mod routes;

use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::builtins::BUILTINS;
use crate::gaps::Values;
use crate::language::{pick, refuse};
use crate::tables::{NewTemplate, Template};
use crate::{attachments, content, document as text, gaps, social};

#[data]
pub struct Loaded {
    pub title: String,
    pub emoji: String,
    pub doc: Value,
    pub labels: Vec<String>,
    pub gaps: Vec<gaps::Gap>,
}

impl Loaded {
    fn new(title: &str, emoji: &str, doc: Value, labels: Vec<String>) -> Self {
        Self {
            gaps: gaps::of(title, &doc),
            title: title.to_owned(),
            emoji: emoji.to_owned(),
            doc,
            labels,
        }
    }

    pub fn fill(&mut self, values: &Values) {
        self.title = gaps::filled(&self.title, values)
            .chars()
            .take(250)
            .collect();
        gaps::fill(&mut self.doc, values);
    }
}

#[data]
pub struct TemplateRow {
    pub id: String,
    pub group: String,
    pub title: String,
    pub emoji: String,
    pub description: String,
    pub custom: Option<Id>,
}

#[data]
pub struct TemplateInput {
    pub title: String,
    #[serde(default)]
    pub description: String,
}

pub fn list(access: &Access, space: Id) -> Result<Vec<TemplateRow>> {
    let german = access.german();
    let built = BUILTINS.iter().map(|one| TemplateRow {
        id: format!("builtin:{}", one.id),
        group: one.group.to_owned(),
        title: pick(german, one.title.0, one.title.1).to_owned(),
        emoji: one.emoji.to_owned(),
        description: pick(german, one.description.0, one.description.1).to_owned(),
        custom: None,
    });
    let mut out: Vec<TemplateRow> = built.collect();
    out.extend(custom(access, space)?);
    Ok(out)
}

pub fn custom(access: &Access, space: Id) -> Result<Vec<TemplateRow>> {
    access.require_space(space, Role::View)?;
    let rows: Vec<(Id, String, String, String)> = acloud::db::statement(
        "SELECT id, title, emoji, description FROM template WHERE space = $1 ORDER BY lower(title), id LIMIT 200",
    )
    .bind(space)
    .rows()?;
    let shown = rows
        .into_iter()
        .map(|(id, title, emoji, description)| TemplateRow {
            id: format!("custom:{id}"),
            group: "own".to_owned(),
            title,
            emoji,
            description,
            custom: Some(id),
        });
    Ok(shown.collect())
}

pub fn preview(access: &Access, space: Id, id: &str) -> Result<Loaded> {
    access.require_space(space, Role::View)?;
    let mut loaded = load(access, space, id)?;
    if let Some(number) = own(id) {
        loaded.doc = files::drawn(number, loaded.doc)?;
    }
    Ok(loaded)
}

fn own(id: &str) -> Option<Id> {
    id.strip_prefix("custom:")?.parse().ok()
}

pub fn give(id: &str, page: Id) -> Result<()> {
    own(id).map_or(Ok(()), |number| files::give(number, page))
}

pub fn load(access: &Access, space: Id, id: &str) -> Result<Loaded> {
    if id.is_empty() {
        return Ok(Loaded::new("", "", text::blank(), Vec::new()));
    }
    if let Some(name) = id.strip_prefix("builtin:") {
        let german = access.german();
        let built = BUILTINS.iter().find(|one| one.id == name);
        let built = built.ok_or_else(Error::not_found)?;
        let title = pick(german, built.title.0, built.title.1);
        return Ok(Loaded::new(
            title,
            built.emoji,
            built.doc(german),
            Vec::new(),
        ));
    }
    let found = in_space(space, own(id).ok_or_else(Error::not_found)?)?;
    let labels = found.labels.map(|labels| labels.0).unwrap_or_default();
    Ok(Loaded::new(
        &found.title,
        &found.emoji,
        crate::blocks::renewed(found.doc.0),
        labels,
    ))
}

fn in_space(space: Id, id: Id) -> Result<Template> {
    let found = Template::get(id)?;
    if found.space == space {
        return Ok(found);
    }
    Err(Error::not_found())
}

fn clean(input: &TemplateInput) -> Result<(String, String)> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return Err(refuse(
            "A template needs a name of at most 120 characters",
            "Eine Vorlage braucht einen Namen mit höchstens 120 Zeichen",
        ));
    }
    let description = input.description.trim().chars().take(500).collect();
    Ok((title.to_owned(), description))
}

pub fn save(access: &Access, page: Id, input: &TemplateInput) -> Result<Id> {
    let page = access.page(page, Role::Edit)?.page;
    access.require_open_space(page.space, Role::Edit)?;
    let (title, description) = clean(input)?;
    let doc = content::shown_doc(access, &page)?;
    let made = Template::insert(NewTemplate {
        space: page.space,
        owner: access.me().to_owned(),
        title,
        emoji: page.emoji.clone(),
        description,
        doc: Json(doc.clone()),
        created_at: Timestamp::now(),
        labels: Some(Json(social::labels_of(page.id)?)),
    })?;
    files::borrow(made.id, &doc, &attachments::of(page.id)?)?;
    Ok(made.id)
}

pub fn delete(access: &Access, space: Id, id: Id) -> Result<()> {
    access.require_open_space(space, Role::Edit)?;
    in_space(space, id)?;
    let left = files::of(id)?.into_iter().map(|one| one.blob).collect();
    Template::delete(id)?;
    attachments::release_if_unused(left)
}
