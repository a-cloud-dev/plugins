use acloud::prelude::*;

use super::entries::{cursor, in_turn};
use super::types::Timeline;
use crate::context::Caller;

const MOST: u32 = 100;
const SHORTEST: usize = 2;
const LONGEST: usize = 200;
const NEAR: i64 = 50_000;

const FOUND: &str = r#"SELECT s."id", s."event" FROM "said" s
    WHERE s."kind" = 'message' AND NOT s."redacted" AND s."id" < $2 AND s."id" >= $3
        AND s."text" ILIKE ALL(ARRAY(SELECT jsonb_array_elements_text($4::jsonb)))
        AND s."text" NOT ILIKE ALL(ARRAY(SELECT jsonb_array_elements_text($5::jsonb)))
        AND (($6::jsonb IS NULL AND NOT $12) OR ($12 AND s."person" = $1)
            OR s."person" = ANY(ARRAY(SELECT DISTINCT n."person" FROM "membership" n
                WHERE n."name" ILIKE ANY(ARRAY(SELECT jsonb_array_elements_text($6::jsonb))))))
        AND ($7::text IS NULL OR s."room" = $7) AND (NOT $8 OR s."blob" IS NOT NULL OR s."node" IS NOT NULL)
        AND ($9::timestamptz IS NULL OR s."at" >= $9) AND ($10::timestamptz IS NULL OR s."at" < $10)
        AND s."position" >= (SELECT m."since" FROM "membership" m
            WHERE m."room" = s."room" AND m."person" = $1 AND m."state" = 'join')
    ORDER BY s."id" DESC LIMIT $11"#;

fn patterns(words: &[String]) -> Json<Vec<String>> {
    let escaped = words.iter().map(|word| {
        let plain = word.replace('\\', "\\\\").replace('%', "\\%");
        format!("%{}%", plain.replace('_', "\\_"))
    });
    Json(escaped.collect())
}

#[derive(Default)]
pub struct Sought<'a> {
    pub words: Vec<String>,
    pub without: Vec<String>,
    pub from: Vec<String>,
    pub mine: bool,
    pub room: Option<&'a str>,
    pub files: bool,
    pub since: Option<Timestamp>,
    pub until: Option<Timestamp>,
}

impl Sought<'_> {
    fn rows(&self, me: &str, below: i64, least: i64, limit: usize) -> Result<Vec<(i64, String)>> {
        let from = (!self.from.is_empty()).then(|| patterns(&self.from));
        acloud::db::statement(FOUND)
            .bind(me.to_owned())
            .bind(below)
            .bind(least)
            .bind(patterns(&self.words))
            .bind(patterns(&self.without))
            .bind(from)
            .bind(self.room.map(str::to_owned))
            .bind(self.files)
            .bind(self.since)
            .bind(self.until)
            .bind(i64::try_from(limit).map_err(Error::internal)?)
            .bind(self.mine)
            .rows()
    }
}

fn newest() -> Result<i64> {
    let found: Option<(i64,)> =
        acloud::db::statement(r#"SELECT "id" FROM "said" ORDER BY "id" DESC LIMIT 1"#).one()?;
    Ok(found.map_or(0, |(id,)| id.saturating_add(1)))
}

pub fn find(
    caller: &Caller,
    sought: &Sought<'_>,
    after: Option<&str>,
    limit: u32,
) -> Result<Timeline> {
    let is_long = |word: &String| (SHORTEST..=LONGEST).contains(&word.chars().count());
    if !sought.words.iter().any(is_long) {
        return Err(Error::invalid("problem.searchMore"));
    }
    let limit = limit.clamp(1, MOST);
    let wanted = limit as usize + 1;
    let below = after.map_or_else(newest, cursor)?;
    let near = if sought.room.is_some() {
        0
    } else {
        below.saturating_sub(NEAR).max(0)
    };
    let mut found = sought.rows(&caller.id, below, near, wanted)?;
    if near > 0 && found.len() < wanted {
        found.extend(sought.rows(&caller.id, near, 0, wanted - found.len())?);
    }
    let has_more = found.len() == wanted;
    found.truncate(limit as usize);
    let next = found.last().map(|(id, _)| id.to_string());
    let ids: Vec<String> = found.into_iter().map(|(_, event)| event).collect();
    Ok(Timeline {
        events: in_turn(caller, &ids)?,
        previous: None,
        next: next.filter(|_| has_more),
    })
}
