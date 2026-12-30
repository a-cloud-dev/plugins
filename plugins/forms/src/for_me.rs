use acloud::db::statement;
use acloud::prelude::*;

use crate::sending::{self, Door};
use crate::tables::{Answer, Crowd, Form};
use crate::views::ids;

const AT_ONCE: i64 = 100;

#[data]
pub struct ToFill {
    pub id: Id,
    pub title: String,
    pub until: Option<Timestamp>,
}

#[data]
pub struct ToDecide {
    pub code: String,
    pub title: String,
    pub name: String,
    pub sent_at: Option<Timestamp>,
}

#[data]
pub struct Sent {
    pub code: String,
    pub title: String,
    pub state: String,
    pub sent_at: Option<Timestamp>,
}

#[acloud::view]
pub struct ForMe {
    pub fill: Vec<ToFill>,
    pub decide: Vec<ToDecide>,
    pub sent: Vec<Sent>,
}

fn to_fill(me: &str) -> Result<Vec<ToFill>> {
    let found: Vec<(Id,)> = statement(
        r#"SELECT "f"."id" FROM "form" AS "f"
           WHERE "f"."id" IN (SELECT "value"::bigint FROM jsonb_array_elements_text($1))
             AND "f"."state" = 'open' AND "f"."deleted_at" IS NULL AND "f"."owner" <> $2
             AND NOT EXISTS (SELECT 1 FROM "answer" AS "a" WHERE "a"."form" = "f"."id" AND "a"."person" = $2)
           ORDER BY "f"."id" DESC LIMIT $3"#,
    )
    .bind(ids("sheet", "fill")?)
    .bind(me.to_owned())
    .bind(AT_ONCE)
    .rows()?;
    let wanted: Vec<Id> = found.into_iter().map(|row| row.0).collect();
    let crowds = Crowd::query()
        .filter(Crowd::FORM.is_in(wanted.clone()))
        .all()?;
    let took_part = |form: Id| {
        let mut crowds = crowds.iter().filter(|crowd| crowd.form == form);
        crowds.any(|crowd| crowd.people.iter().any(|one| one == me))
    };
    let forms = Form::query()
        .filter(Form::ID.is_in(wanted))
        .order_by_desc("id")
        .all()?;
    let mut rows = Vec::new();
    for form in forms {
        if !took_part(form.id) && sending::door_for(&form, me)? == Door::Open {
            rows.push(ToFill {
                id: form.id,
                title: form.title,
                until: form.rules.until,
            });
        }
    }
    Ok(rows)
}

type Asked = (String, String, Option<String>, Option<Timestamp>);

fn to_decide(me: &str) -> Result<Vec<ToDecide>> {
    let found: Vec<Asked> = statement(
        r#"SELECT "a"."code", "f"."title", "a"."person", "a"."sent_at" FROM "decider" AS "d"
           JOIN "answer" AS "a" ON "a"."id" = "d"."answer"
           JOIN "form" AS "f" ON "f"."id" = "a"."form"
           WHERE "d"."person" = $1 AND NOT "d"."agreed" AND "a"."state" = 'waiting' AND "f"."deleted_at" IS NULL
           ORDER BY "a"."id" LIMIT $2"#,
    )
    .bind(me.to_owned())
    .bind(AT_ONCE)
    .rows()?;
    let mut people: Vec<String> = found.iter().filter_map(|row| row.2.clone()).collect();
    people.sort_unstable();
    people.dedup();
    let people = acloud::people(&people)?;
    let row = |(code, title, person, sent_at): Asked| ToDecide {
        name: people
            .iter()
            .find(|one| Some(&one.id) == person.as_ref())
            .map_or_else(String::new, |one| one.name.clone()),
        code,
        title,
        sent_at,
    };
    Ok(found.into_iter().map(row).collect())
}

fn sent(me: &str) -> Result<Vec<Sent>> {
    let answers = Answer::query()
        .filter(Answer::PERSON.eq(me.to_owned()))
        .order_by_desc("id")
        .page(Page {
            offset: 0,
            limit: 100,
        })
        .all()?;
    let forms = Form::query()
        .filter(Form::ID.is_in(answers.iter().map(|one| one.form).collect::<Vec<_>>()))
        .all()?;
    let row = |answer: Answer| {
        let form = forms.iter().find(|form| form.id == answer.form)?;
        form.deleted_at.is_none().then(|| Sent {
            code: answer.code,
            title: form.title.clone(),
            state: answer.state,
            sent_at: answer.sent_at,
        })
    };
    Ok(answers.into_iter().filter_map(row).collect())
}

pub fn show() -> Result<ForMe> {
    let me = me()?.id;
    Ok(ForMe {
        fill: to_fill(&me)?,
        decide: to_decide(&me)?,
        sent: sent(&me)?,
    })
}
