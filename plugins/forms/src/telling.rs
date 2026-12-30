use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::hiding::FIVE;
use crate::language::refuse;
use crate::results::{follower, held};
use crate::tables::{Follower, Form, Results};

const AT_ONCE: i64 = 500;

fn last_answer(form: Id) -> Result<i64> {
    let last: Option<(Option<i64>,)> =
        statement(r#"SELECT max("id") FROM "answer" WHERE "form" = $1 AND "shown""#)
            .bind(form)
            .one()?;
    Ok(last.and_then(|last| last.0).unwrap_or_default())
}

pub fn mine(form: Id) -> Result<String> {
    let found = Follower::query()
        .filter(Follower::FORM.eq(form))
        .filter(Follower::PERSON.eq(me()?.id))
        .first()?;
    Ok(found.map_or_else(String::new, |held| held.tell))
}

pub fn choose(id: Id, tell: &str) -> Result<()> {
    let form = held(id)?.form;
    let is_fine = matches!(tell, "" | "daily") || (tell == "each" && form.rules.names);
    if !is_fine {
        return Err(refuse(
            "Without names you hear of new answers at most once a day.",
            "Ohne Namen hörst du höchstens einmal am Tag von neuen Antworten.",
        ));
    }
    let told = last_answer(id)?;
    let held = follower(id)?;
    Follower {
        tell: tell.to_owned(),
        told,
        ..held
    }
    .update()?;
    Ok(())
}

fn path(form: Id) -> String {
    format!("/forms/{form}/answers")
}

pub fn answered(form: &Form, by: &str) -> Result<()> {
    if !form.rules.names {
        return Ok(());
    }
    let found = Follower::query()
        .filter(Follower::FORM.eq(form.id))
        .filter(Follower::TELL.eq("each".to_owned()))
        .all()?;
    let people = found.into_iter().map(|held| held.person);
    let people: Vec<String> = people.filter(|person| person != by).collect();
    if people.is_empty() {
        return Ok(());
    }
    Notification::new("answer", &Results::item(form.id), path(form.id))
        .argument("title", form.title.clone())
        .send(&people)?;
    Ok(())
}

type Fresh = (Id, String, Id, String, bool, i64, i64);

pub fn daily() -> Result<()> {
    let fresh: Vec<Fresh> = statement(
        r#"SELECT "w"."id", "w"."person", "f"."id", "f"."title", "f"."rules" -> 'names' = 'true'::jsonb, count("a"."id"), max("a"."id")
           FROM "follower" AS "w"
           JOIN "form" AS "f" ON "f"."id" = "w"."form"
           JOIN "answer" AS "a" ON "a"."form" = "f"."id" AND "a"."shown" AND "a"."id" > "w"."told"
           WHERE "w"."tell" = 'daily' AND "f"."deleted_at" IS NULL
           GROUP BY "w"."id", "w"."person", "f"."id", "f"."title", "f"."rules" ORDER BY "w"."id" LIMIT $1"#,
    )
    .bind(AT_ONCE)
    .rows()?;
    for (held, person, form, title, names, count, last) in fresh {
        if !names && count < FIVE {
            continue;
        }
        Notification::new("answers", &Results::item(form), path(form))
            .argument("title", title)
            .argument("count", count.to_string())
            .send(&[person])?;
        statement(r#"UPDATE "follower" SET "told" = $2 WHERE "id" = $1"#)
            .bind(held)
            .bind(last)
            .execute()?;
    }
    Ok(())
}
