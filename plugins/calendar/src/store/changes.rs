use acloud::db;
use acloud::prelude::*;

use super::events::{self, Head};
use super::roles::Sight;
use super::{Access, Calendar};

const PAGE: usize = 1_000;

pub struct Changes {
    pub seq: i64,
    pub changed: Vec<Head>,
    pub gone: Vec<String>,
}

fn gone(calendar: &Calendar, since: i64) -> Result<Vec<String>> {
    let mut names = Vec::new();
    let mut last = since;
    loop {
        let rows = db::statement(
            r#"SELECT "seq", "name" FROM "gone"
               WHERE "calendar" = $1 AND "seq" > $2 AND "seq" <= $3
               ORDER BY "seq" LIMIT 1000"#,
        )
        .bind(calendar.id)
        .bind(last)
        .bind(calendar.seq)
        .rows::<(i64, String)>()?;
        let is_last = rows.len() < PAGE;
        last = rows.last().map_or(last, |(seq, _)| *seq);
        names.extend(rows.into_iter().map(|(_, name)| name));
        if is_last {
            return Ok(names);
        }
    }
}

pub fn since(access: &Access, since: i64) -> Result<Option<Changes>> {
    let calendar = &access.calendar;
    let is_forgotten = since != 0 && since < calendar.forgotten;
    if since < 0 || since > calendar.seq || is_forgotten {
        return Ok(None);
    }
    let gone = if since == 0 {
        Vec::new()
    } else {
        gone(calendar, since)?
    };
    let (hidden, changed): (Vec<_>, Vec<_>) = events::changed(calendar, since)?
        .into_iter()
        .partition(|head| access.role.sight(&head.class) == Sight::Hidden);
    let hidden = hidden.into_iter().filter(|_| since != 0);
    Ok(Some(Changes {
        seq: calendar.seq,
        changed,
        gone: gone
            .into_iter()
            .chain(hidden.map(|head| head.name))
            .collect(),
    }))
}
