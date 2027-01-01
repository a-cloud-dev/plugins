use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::sharing::accessible;

use crate::answer::Values;
use crate::brands::{self, Dress, Named};
use crate::paper::{Head, Item, Rules};
use crate::reminding::{self, Turnout};
use crate::rights::{self, Held};
use crate::sending::{self, Door};
use crate::sharing::Who;
use crate::visitor::visitor;
use crate::{approval, replies, turns};

const AT_ONCE: i64 = 50;

#[data]
pub struct HomeInput {
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub from: u32,
}

#[data]
pub struct FormRow {
    pub id: Id,
    pub title: String,
    pub state: String,
    pub edited_at: Timestamp,
    pub mine: bool,
}

#[acloud::view]
pub struct Home {
    pub part: String,
    pub q: String,
    pub from: u32,
    pub total: i64,
    pub forms: Vec<FormRow>,
}

const FORMS: &str = r#"SELECT "id", "title", "state", "edited_at", "owner" = $2, count(*) OVER ()
    FROM "form"
    WHERE "id" IN (SELECT "value"::bigint FROM jsonb_array_elements_text($1))
      AND ("deleted_at" IS NOT NULL) = $3 AND (NOT $3 OR "owner" = $2)
      AND strpos(lower("title"), lower($4)) > 0
    ORDER BY "edited_at" DESC, "id" DESC LIMIT $5 OFFSET $6"#;

type Found = (Id, String, String, Timestamp, bool, i64);

pub fn ids(kind: &str, action: &str) -> Result<Json<Vec<String>>> {
    let held = accessible(kind, action)?;
    Ok(Json(held.into_iter().map(|one| one.id).collect()))
}

pub fn home(input: HomeInput) -> Result<Home> {
    let rows: Vec<Found> = statement(FORMS)
        .bind(ids("form", "view")?)
        .bind(me()?.id)
        .bind(input.part == "bin")
        .bind(input.q.clone())
        .bind(AT_ONCE)
        .bind(i64::from(input.from))
        .rows()?;
    let total = rows.first().map_or(0, |row| row.5);
    let row = |(id, title, state, edited_at, mine, _): Found| FormRow {
        id,
        title,
        state,
        edited_at,
        mine,
    };
    Ok(Home {
        total,
        forms: rows.into_iter().map(row).collect(),
        part: input.part,
        q: input.q,
        from: input.from,
    })
}

#[data]
pub struct Frame {
    pub id: Id,
    pub title: String,
    pub state: String,
    pub edit: bool,
    pub share: bool,
    pub answers: bool,
    pub owner: bool,
}

pub fn frame(held: &Held) -> Result<Frame> {
    Ok(Frame {
        id: held.form.id,
        title: held.form.title.clone(),
        state: held.form.state.clone(),
        edit: held.mine.edit,
        share: held.mine.share,
        answers: held.mine.answers,
        owner: held.form.owner == me()?.id,
    })
}

#[data]
pub struct Sheets {
    pub rev: i64,
    pub head: Head,
    pub items: Vec<Item>,
}

#[acloud::view]
pub struct Edit {
    pub frame: Frame,
    pub sheets: Sheets,
    pub rules: Rules,
    pub brand: Option<Dress>,
    pub brands: Vec<Named>,
    pub answered: bool,
}

pub fn edit(id: Id) -> Result<Edit> {
    let held = rights::held(id)?;
    Ok(Edit {
        answered: held.form.state != "draft" && sending::count(id)? > 0,
        frame: frame(&held)?,
        brand: brands::dress(held.form.brand)?,
        brands: if held.mine.edit {
            brands::named()?
        } else {
            Vec::new()
        },
        rules: held.form.rules.0,
        sheets: Sheets {
            rev: held.form.rev,
            head: held.form.head.0,
            items: held.form.paper.0.items,
        },
    })
}

#[acloud::view]
pub struct Look {
    pub frame: Frame,
    pub head: Head,
    pub brand: Option<Dress>,
    pub items: Vec<Item>,
    pub rules: Rules,
    pub full: Vec<String>,
}

pub fn look(id: Id) -> Result<Look> {
    let held = rights::held(id)?;
    Ok(Look {
        frame: frame(&held)?,
        brand: brands::dress(held.form.brand)?,
        full: if held.mine.answers {
            sending::full(&held.form, None)?
        } else {
            Vec::new()
        },
        head: held.form.head.0,
        items: held.form.paper.0.items,
        rules: held.form.rules.0,
    })
}

#[acloud::view]
pub struct Fill {
    pub id: Id,
    pub head: Head,
    pub brand: Option<Dress>,
    pub items: Vec<Item>,
    pub full: Vec<String>,
    pub door: Door,
    pub from: Option<Timestamp>,
    pub closed: String,
    pub names: bool,
    pub once: bool,
    pub progress: bool,
    pub answered: bool,
    pub own: Option<Own>,
    pub start: Values,
    pub given: BTreeMap<String, String>,
    pub code: Option<String>,
}

fn without_solutions(item: Item) -> Item {
    Item {
        right: Vec::new(),
        praise: String::new(),
        correction: String::new(),
        ..item
    }
}

#[data]
pub struct Own {
    pub code: String,
    pub changes: bool,
}

const MOST_GIVEN: usize = 100;
const MOST_LETTERS: usize = 2000;

pub fn fill(id: Id, mut given: BTreeMap<String, String>) -> Result<Fill> {
    let (who, form) = visitor(id)?;
    let door = sending::door_for(&form, &who.person)?;
    let answered = form.rules.once && sending::has_answered(&form, &who)?;
    let code = given.remove("change");
    given.retain(|key, text| form.paper.find(key).is_some() && text.len() <= MOST_LETTERS);
    let start = match &code {
        Some(code) => replies::own_values(&form, &who.person, code)?,
        None => Values::new(),
    };
    let own = match sending::own(&form, &who)? {
        Some(answer) => Some(Own {
            changes: replies::can_change(&form, &answer)?,
            code: answer.code,
        }),
        None => None,
    };
    let is_shown = code.is_some() || (door == Door::Open && !answered);
    let full = if is_shown {
        sending::full(&form, code.as_deref())?
    } else {
        Vec::new()
    };
    let items = if is_shown {
        form.paper.0.items
    } else {
        Vec::new()
    };
    let rules = form.rules.0;
    Ok(Fill {
        id,
        brand: brands::dress(form.brand)?,
        head: form.head.0,
        items: items.into_iter().map(without_solutions).collect(),
        full,
        door,
        from: rules.from,
        closed: rules.closed,
        names: rules.names,
        once: rules.once,
        progress: rules.progress,
        answered: answered && code.is_none(),
        own,
        start,
        given: given.into_iter().take(MOST_GIVEN).collect(),
        code,
    })
}

#[acloud::view]
pub struct Settings {
    pub frame: Frame,
    pub rules: Rules,
    pub answered: bool,
    pub approvers: Vec<Who>,
    pub undecided: bool,
    pub left: usize,
    pub turnout: Option<Turnout>,
}

pub fn settings(id: Id) -> Result<Settings> {
    let held = rights::to_edit(id)?;
    let turnout = if held.mine.share {
        reminding::turnout(&held.form)?
    } else {
        None
    };
    let approvers = approval::list(id)?;
    Ok(Settings {
        frame: frame(&held)?,
        undecided: held.form.rules.approval && approvers.is_empty(),
        left: turns::left(id)?.len(),
        approvers,
        turnout,
        rules: held.form.rules.0,
        answered: sending::count(id)? > 0,
    })
}
