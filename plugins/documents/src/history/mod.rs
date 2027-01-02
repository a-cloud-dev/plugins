mod state;
mod step;

use std::cell::Cell;

use acloud::db::statement;
use acloud::prelude::*;

use crate::pieces::MOST_LETTERS;
use state::states;
pub use step::Step;
use step::steps;

const SHOWN: i64 = 100;

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum By {
    #[default]
    Person,
    Program,
    Assistant,
    Rule,
    Undo,
    Paper,
}

const NAMES: [(By, &str); 6] = [
    (By::Person, "person"),
    (By::Program, "program"),
    (By::Assistant, "assistant"),
    (By::Rule, "rule"),
    (By::Undo, "undo"),
    (By::Paper, "paper"),
];

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    pub made: Timestamp,
    pub by: By,
    pub steps: Vec<Step>,
}

thread_local! {
    static ACTING: Cell<(By, bool)> = const { Cell::new((By::Person, false)) };
}

struct Before((By, bool));

impl Drop for Before {
    fn drop(&mut self) {
        ACTING.set(self.0);
    }
}

pub fn acting<T>(by: By, work: impl FnOnce() -> T) -> T {
    let (_, is_noted) = ACTING.get();
    let _before = Before(ACTING.replace((by, is_noted)));
    work()
}

pub fn noting<T>(person: &str, ids: &[i64], work: impl FnOnce() -> Result<T>) -> Result<T> {
    let (by, is_noted) = ACTING.get();
    if is_noted || ids.is_empty() {
        return work();
    }
    let old = states(person, ids)?;
    let done = {
        let _before = Before(ACTING.replace((by, true)));
        work()?
    };
    let new = states(person, ids)?;
    let changed: Vec<(i64, Vec<Step>)> = new
        .iter()
        .filter_map(|(id, now)| Some((*id, steps(old.get(id)?, now))))
        .filter(|(_, steps)| !steps.is_empty())
        .collect();
    if changed.is_empty() {
        return Ok(done);
    }
    let name = NAMES.iter().find(|(one, _)| *one == by);
    statement(
        r#"INSERT INTO "story" ("document", "made", "by", "steps")
           SELECT (e.pair->>0)::bigint, $2, $3, e.pair->1 FROM jsonb_array_elements($1) AS e(pair)"#,
    )
    .bind(Json(changed))
    .bind(Timestamp::now())
    .bind(name.map_or("person", |(_, name)| name).to_owned())
    .execute()?;
    Ok(done)
}

pub fn moments(document: i64) -> Result<Vec<Happened>> {
    let rows: Vec<(Timestamp, String, Json<Vec<Step>>)> = statement(
        r#"SELECT "made", "by", "steps" FROM (
               SELECT "id", "made", "by", "steps",
                      sum(octet_length("steps"::text)) OVER (ORDER BY "id" DESC) AS "far"
               FROM "story" WHERE "document" = $1) s
           WHERE "far" <= $3 ORDER BY "id" DESC LIMIT $2"#,
    )
    .bind(document)
    .bind(SHOWN)
    .bind(MOST_LETTERS)
    .rows()?;
    let moments = rows.into_iter().map(|(made, by, steps)| Happened {
        made,
        by: NAMES
            .iter()
            .find(|(_, name)| *name == by)
            .map(|(by, _)| *by)
            .unwrap_or_default(),
        steps: steps.0,
    });
    Ok(moments.collect())
}
