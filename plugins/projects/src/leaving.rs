use acloud::ErrorKind;
use acloud::db::{save, statement};
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;

struct Kind {
    name: &'static str,
    given: &'static str,
    dropped: &'static str,
    unlisted: &'static str,
}

const KINDS: [Kind; 3] = [
    Kind {
        name: "saved_filter",
        given: r#"UPDATE "saved_filter" SET "owner_id" = $3 WHERE "id" = $1 AND "owner_id" = $2"#,
        dropped: r#"DELETE FROM "saved_filter" WHERE "id" = $1"#,
        unlisted: r#"DELETE FROM "saved_filter" WHERE "owner_id" = $1 AND NOT ($2::jsonb @> to_jsonb("id"))"#,
    },
    Kind {
        name: "dashboard",
        given: r#"WITH "tiles" AS (UPDATE "gadget" SET "user_id" = $3 WHERE "dashboard_id" = $1 AND "user_id" = $2)
            UPDATE "dashboard" SET "owner_id" = $3 WHERE "id" = $1 AND "owner_id" = $2"#,
        dropped: r#"DELETE FROM "dashboard" WHERE "id" = $1"#,
        unlisted: r#"DELETE FROM "dashboard" WHERE "owner_id" = $1 AND NOT ($2::jsonb @> to_jsonb("id"))"#,
    },
    Kind {
        name: "saved_plan",
        given: r#"UPDATE "saved_plan" SET "owner_id" = $3 WHERE "id" = $1 AND "owner_id" = $2"#,
        dropped: r#"DELETE FROM "saved_plan" WHERE "id" = $1"#,
        unlisted: r#"DELETE FROM "saved_plan" WHERE "owner_id" = $1 AND NOT ($2::jsonb @> to_jsonb("id"))"#,
    },
];

pub fn settle(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let things = gone.things()?;
    for kind in &KINDS {
        let of_kind = things.iter().filter(|thing| thing.kind == kind.name);
        let (alone, shared): (Vec<&Thing>, Vec<&Thing>) =
            of_kind.partition(|thing| thing.shares.is_empty());
        for thing in alone {
            let id: i64 = thing.id.parse()?;
            statement(kind.dropped).bind(id).execute()?;
            save()?;
            gone.unregister(thing)?;
        }
        if let GivenTo::Person(to) = &given_to {
            for thing in &shared {
                hand_over(gone, kind, thing, to)?;
            }
        }
        let shared: Vec<i64> = shared
            .iter()
            .map(|thing| thing.id.parse())
            .collect::<std::result::Result<_, _>>()?;
        statement(kind.unlisted)
            .bind(gone.person().to_owned())
            .bind(Json(shared))
            .execute()?;
    }
    save()
}

fn give(kind: &Kind, thing: &Thing, (from, to): (&str, &str)) -> Result<()> {
    statement(kind.given)
        .bind(thing.id.parse::<i64>()?)
        .bind(from.to_owned())
        .bind(to.to_owned())
        .execute()?;
    save()
}

fn hand_over(gone: &Farewell, kind: &Kind, thing: &Thing, to: &str) -> Result<()> {
    give(kind, thing, (gone.person(), to))?;
    match gone.hand_over(thing, to) {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
            acloud::log::warn!("{} {} is not handed over", thing.kind, thing.id);
            gone.given_to()?;
            give(kind, thing, (to, gone.person()))
        }
        done => done,
    }
}
