use acloud::ErrorKind;
use acloud::db::statement;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;

use crate::tables::{Crowd, Decider, Form, NewDecider};
use crate::{approval, brands, finding, forms};

const KINDS: [&str; 4] = ["form", "results", "sheet", "office"];
const HANDED: [&str; 2] = [
    r#"UPDATE "form" SET "owner" = $2 WHERE "owner" = $1"#,
    r#"UPDATE "brand" SET "owner" = $2 WHERE "owner" = $1"#,
];
const OWN: [&str; 2] = [
    r#"DELETE FROM "follower" WHERE "person" = $1"#,
    r#"DELETE FROM "approver" WHERE "person" = $1"#,
];

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::Farewell;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        super::settle(&gone)
    }
}

fn hand_over(gone: &Farewell, things: &[Thing], to: &str) -> Result<()> {
    for thing in things {
        match gone.hand_over(thing, to) {
            Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
                acloud::log::warn!("{} {} is not handed over", thing.kind, thing.id);
            }
            done => done?,
        }
    }
    for sql in HANDED {
        statement(sql)
            .bind(gone.person().to_owned())
            .bind(to.to_owned())
            .execute()?;
    }
    Ok(())
}

fn let_go(gone: &Farewell, things: &[Thing]) -> Result<()> {
    for thing in things.iter().filter(|thing| thing.kind == "form") {
        let parts: Vec<&Thing> = things
            .iter()
            .filter(|one| one.id == thing.id && KINDS.contains(&one.kind.as_str()))
            .collect();
        if parts.iter().any(|part| !part.shares.is_empty()) {
            continue;
        }
        for part in parts {
            gone.unregister(part)?;
        }
        forms::drop_rows(thing.id.parse()?)?;
    }
    let brands = things.iter().filter(|thing| thing.kind == "brand");
    for thing in brands.filter(|thing| thing.shares.is_empty()) {
        gone.unregister(thing)?;
        brands::drop_rows(thing.id.parse()?)?;
    }
    Ok(())
}

fn leave_requests(person: &str) -> Result<()> {
    let waiting = Decider::query()
        .filter(Decider::PERSON.eq(person.to_owned()))
        .all()?;
    for held in waiting {
        Decider::delete(held.id)?;
        let others = Decider::query().filter(Decider::ANSWER.eq(held.answer));
        if others.count()? == 0 {
            let owner: Option<(String,)> = statement(
                r#"SELECT "f"."owner" FROM "form" AS "f" JOIN "answer" AS "a" ON "a"."form" = "f"."id"
                   WHERE "a"."id" = $1 AND "a"."state" IN ('waiting', 'asked')"#,
            )
            .bind(held.answer)
            .one()?;
            if let Some((owner,)) = owner.filter(|row| row.0 != person) {
                Decider::insert(NewDecider {
                    answer: held.answer,
                    person: owner,
                    agreed: false,
                })?;
            }
        } else {
            approval::close(held.answer)?;
        }
    }
    Ok(())
}

fn leave_crowds(person: &str) -> Result<()> {
    let found: Vec<(Id,)> = statement(
        r#"SELECT "c"."id" FROM "crowd" AS "c"
           WHERE EXISTS (SELECT 1 FROM jsonb_array_elements_text("c"."people") AS "one" WHERE "one" = $1)"#,
    )
    .bind(person.to_owned())
    .rows()?;
    for (id,) in found {
        let mut crowd = Crowd::get(id)?;
        crowd.people.0.retain(|one| one != person);
        crowd.update()?;
    }
    Ok(())
}

fn settle(gone: &Farewell) -> Result<()> {
    let things = gone.things()?;
    match gone.given_to()? {
        GivenTo::Person(to) => hand_over(gone, &things, &to)?,
        _ => let_go(gone, &things)?,
    }
    for sql in OWN {
        statement(sql).bind(gone.person().to_owned()).execute()?;
    }
    leave_requests(gone.person())?;
    leave_crowds(gone.person())?;
    let ids = things.iter().filter(|thing| thing.kind == "form");
    for thing in ids {
        if let Some(form) = Form::find(thing.id.parse()?)? {
            finding::write(&form)?;
        }
    }
    Ok(())
}
