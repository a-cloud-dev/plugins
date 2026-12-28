use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::comments;
use crate::names::Names;
use crate::{access, fail, signals};

const LONGEST_SIGN: usize = 64;
const MOST_SIGNS: i64 = 20;

#[acloud::data]
pub struct ReactionView {
    pub sign: String,
    pub people: Vec<String>,
    pub count: i64,
    pub mine: bool,
}

const FOUND: &str = r#"SELECT "comment_id", "sign", "user_id" FROM "reaction"
  WHERE "comment_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
  ORDER BY "id" LIMIT 5000"#;

pub fn of(comments: &[i64]) -> Result<HashMap<i64, Vec<ReactionView>>> {
    if comments.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(i64, String, String)> = acloud::db::statement(FOUND)
        .bind(Json(json!(comments)))
        .rows()?;
    let names = Names::load(rows.iter().map(|(_, _, person)| person.clone()))?;
    let me = access::person();
    let mut found: HashMap<i64, Vec<ReactionView>> = HashMap::new();
    for (comment, sign, person) in rows {
        let held = found.entry(comment).or_default();
        let at = held.iter().position(|view| view.sign == sign);
        let at = at.unwrap_or_else(|| {
            held.push(ReactionView {
                sign,
                people: Vec::new(),
                count: 0,
                mine: false,
            });
            held.len() - 1
        });
        if let Some(view) = held.get_mut(at) {
            view.count += 1;
            view.mine |= person == me;
            view.people.extend(names.get(&person));
        }
    }
    Ok(found)
}

fn is_sign(text: &str) -> bool {
    let is_odd = |letter: char| letter.is_whitespace() || letter.is_control();
    let letters = text.chars().filter(|letter| letter.is_alphabetic()).count();
    text.len() <= LONGEST_SIGN && !text.is_ascii() && !text.contains(is_odd) && letters < 2
}

const OTHERS: &str = r#"SELECT count(*) FROM "reaction"
  WHERE "comment_id" = $1 AND "user_id" = $2 AND "sign" <> $3"#;

fn has_room(comment: i64, sign: &str) -> Result<()> {
    let others: Option<(i64,)> = acloud::db::statement(OTHERS)
        .bind(comment)
        .bind(access::person())
        .bind(sign.to_owned())
        .one()?;
    if others.is_none_or(|(count,)| count < MOST_SIGNS) {
        return Ok(());
    }
    Err(fail::invalid(
        "You can give a comment at most 20 reactions.",
        "Du kannst einem Kommentar höchstens 20 Reaktionen geben.",
    ))
}

pub fn set(comment: i64, sign: &str, given: bool) -> Result<i64> {
    if !is_sign(sign) {
        return Err(fail::invalid(
            "This sign cannot be used as a reaction.",
            "Dieses Zeichen gibt es nicht als Reaktion.",
        ));
    }
    let loaded = comments::readable(comment)?;
    if given {
        has_room(comment, sign)?;
    }
    let text = if given {
        r#"INSERT INTO "reaction" ("comment_id", "user_id", "sign") VALUES ($1, $2, $3) ON CONFLICT DO NOTHING"#
    } else {
        r#"DELETE FROM "reaction" WHERE "comment_id" = $1 AND "user_id" = $2 AND "sign" = $3"#
    };
    acloud::db::statement(text)
        .bind(comment)
        .bind(access::person())
        .bind(sign.to_owned())
        .execute()?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)?;
    Ok(loaded.issue.id.get())
}
