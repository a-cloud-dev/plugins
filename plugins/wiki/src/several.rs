use std::collections::BTreeSet;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::pages::{Answer, show};
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::frame::{self, Frame};
use crate::language::refuse;
use crate::moves::{self, MoveInput};
use crate::names::Names;
use crate::part::{Part, Turn};
use crate::undoing::{self, Back};
use crate::{removal, social};

const MOST: usize = 200;
const LISTED: i64 = 100;

const ROWS: &str = crate::visible!(
    "SELECT p.id, p.title, p.emoji, CASE WHEN ",
    crate::sees!("q"),
    " THEN q.title END, p.editor, p.edited_at,
            (SELECT string_agg(l.label, ', ' ORDER BY lower(l.label) COLLATE \"C\") FROM page_label l WHERE l.page = p.id),
            count(*) OVER ()
     FROM wiki_page p JOIN space s ON s.id = p.space LEFT JOIN wiki_page q ON q.id = p.parent
     WHERE p.space = $5 AND p.state = 'current' AND p.published IS NOT NULL AND NOT p.is_post
       AND p.id IS DISTINCT FROM s.home_page
       AND strpos(lower(p.title), lower($6)) > 0 AND ",
    crate::may_see!(),
    " ORDER BY CASE WHEN $7 = 'old' THEN p.edited_at END, CASE WHEN $7 = 'new' THEN p.edited_at END DESC, lower(p.title) COLLATE \"C\", p.id
     LIMIT $8 OFFSET $9"
);

#[data]
#[derive(Clone)]
pub struct ChoiceInput {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub sort: String,
    #[serde(default)]
    pub page: String,
}

#[data]
pub struct SeveralInput {
    pub pages: Vec<Id>,
    pub action: String,
    #[serde(default)]
    pub space: Option<Id>,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub labels: Vec<String>,
}

#[data]
pub struct ChoiceRow {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub above: Option<String>,
    pub editor: Option<String>,
    pub edited_at: Option<Timestamp>,
    pub labels: Option<String>,
}

#[acloud::view]
pub struct SpacePages {
    pub frame: Frame,
    pub filter: ChoiceInput,
    pub rows: Vec<ChoiceRow>,
    pub part: Option<Part>,
}

type Row = (
    Id,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<Timestamp>,
    Option<String>,
    i64,
);

pub fn screen(access: &Access, key: &str, asked: ChoiceInput) -> Result<Answer> {
    let space = frame::by_key(access, key)?;
    let words: String = asked.q.trim().chars().take(200).collect();
    let (found, turn): (Vec<Row>, Turn) = Turn::to(&asked.page, LISTED).read(|turn| {
        access
            .ask(ROWS)
            .bind(space.id)
            .bind(words.clone())
            .bind(asked.sort.clone())
            .bind(turn.size)
            .bind(turn.skip())
            .rows()
    })?;
    let part = turn.part(found.len(), found.first().map_or(0, |row| row.7));
    let names = Names::of(found.iter().filter_map(|row| row.4.as_ref()))?;
    let rows = found.into_iter().map(|row| ChoiceRow {
        id: row.0,
        title: row.1,
        emoji: row.2,
        above: row.3,
        editor: row.4.map(|person| names.name(&person)),
        edited_at: row.5,
        labels: row.6,
    });
    let answer = show(&SpacePages {
        rows: rows.collect(),
        frame: Frame::in_space(access, &space)?,
        filter: asked,
        part,
    })?;
    Ok(crate::live::with_tree(answer, space.id))
}

fn tops(pages: &[Id]) -> Result<Vec<Id>> {
    let covered: Vec<(Id,)> = statement(
        "WITH RECURSIVE wanted AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($1)),
         up AS (
             SELECT p.id AS page, p.parent AS above FROM wiki_page p JOIN wanted ON wanted.id = p.id
             UNION ALL SELECT up.page, p.parent FROM up JOIN wiki_page p ON p.id = up.above)
         SELECT DISTINCT up.page FROM up JOIN wanted ON wanted.id = up.above",
    )
    .bind(Json(json!(pages)))
    .rows()?;
    let covered: BTreeSet<Id> = covered.into_iter().map(|(id,)| id).collect();
    let left = pages.iter().filter(|id| !covered.contains(id));
    Ok(left.copied().collect())
}

fn label(access: &Access, page: Id, input: &SeveralInput) -> Result<()> {
    let mut held = social::labels_of(page)?;
    if input.action == "label" {
        held.extend_from_slice(&input.labels);
    } else {
        let gone: Vec<String> = input
            .labels
            .iter()
            .filter_map(|one| social::clean_label(one))
            .collect();
        held.retain(|one| !gone.contains(one));
    }
    social::set_labels(access, page, &held)
}

impl SeveralInput {
    fn goal(&self) -> Option<MoveInput> {
        self.space.map(|space| MoveInput {
            space,
            parent: self.parent,
            before: None,
        })
    }

    pub fn apply(&self, access: &Access, page: Id) -> Result<()> {
        match (self.action.as_str(), self.goal()) {
            ("label" | "unlabel", _) => label(access, page, self),
            ("archived" | "trashed", _) => removal::set_state(access, page, &self.action),
            ("move", Some(to)) => moves::move_page(access, page, &to),
            _ => Err(Error::not_found()),
        }
    }
}

pub fn named(access: &Access, page: Id, error: Error) -> Error {
    if error.kind() != ErrorKind::Invalid {
        return error;
    }
    let title = access.page(page, Role::View).map(|found| found.page.title);
    let told = format!("{}: {}", title.unwrap_or_default(), error.message());
    refuse(&told, &told)
}

pub fn require_few(pages: usize) -> Result<()> {
    if (1..=MOST).contains(&pages) {
        return Ok(());
    }
    Err(refuse(
        "Choose between 1 and 200 pages",
        "Wähle zwischen 1 und 200 Seiten",
    ))
}

pub fn change(access: &Access, input: &SeveralInput) -> Result<Option<Back>> {
    require_few(input.pages.len())?;
    let pages = if input.action.ends_with("label") {
        input.pages.clone()
    } else {
        tops(&input.pages)?
    };
    let mut steps = Vec::with_capacity(pages.len());
    for page in pages {
        let step = undoing::step(access, page, input);
        steps.push(step.map_err(|error| named(access, page, error))?);
    }
    let steps: Option<Vec<_>> = steps.into_iter().collect();
    Ok(steps.map(|steps| Back {
        action: input.action.clone(),
        to: input.goal(),
        steps,
    }))
}
