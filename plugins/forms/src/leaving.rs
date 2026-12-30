use std::collections::BTreeMap;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::farewell::{Decided, Farewell, GivenTo, Thing};
use acloud::prelude::*;

use crate::tables::{Brand, Crowd, Decider, Form, NewDecider};
use crate::{approval, brands, finding, forms};

const MOST_NAME: usize = 80;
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
    use acloud::farewell::{Decided, Farewell};
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        super::settle(&gone)
    }

    #[on(platform::THING_HANDED_OVER)]
    fn handed_over(thing: Decided) -> Result<()> {
        super::handed_over(&thing)
    }

    #[on(platform::THING_DELETED)]
    fn deleted(thing: Decided) -> Result<()> {
        super::deleted(&thing)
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

fn name_of(title: &str, kind: &str) -> String {
    let title: String = title
        .chars()
        .filter(|sign| !sign.is_control())
        .take(MOST_NAME)
        .collect();
    let title = if title.trim().is_empty() {
        "Forms".to_owned()
    } else {
        title
    };
    match kind {
        "results" => format!("{title} (answers)"),
        "sheet" => format!("{title} (filling in)"),
        "office" => format!("{title} (approval)"),
        _ => title,
    }
}

fn let_go(gone: &Farewell, things: &[Thing], is_kept: bool) -> Result<()> {
    let mut parts: BTreeMap<&str, Vec<&Thing>> = BTreeMap::new();
    for thing in things
        .iter()
        .filter(|one| KINDS.contains(&one.kind.as_str()))
    {
        parts.entry(&thing.id).or_default().push(thing);
    }
    for (id, parts) in parts {
        let form = Form::find(id.parse()?)?;
        let is_shared = parts.iter().any(|part| !part.shares.is_empty());
        let (lonely, title) = (
            parts.iter().filter(|part| part.shares.is_empty()),
            form.as_ref().map(|form| form.title.clone()),
        );
        if let Some(title) = title.filter(|_| is_shared || is_kept) {
            for part in lonely {
                gone.leave(part, &name_of(&title, &part.kind), None)?;
            }
            continue;
        }
        for part in lonely {
            gone.unregister(part)?;
        }
        if form.is_some() {
            forms::drop_rows(id.parse()?)?;
        }
    }
    let brands = things.iter().filter(|thing| thing.kind == "brand");
    for thing in brands.filter(|thing| thing.shares.is_empty()) {
        match Brand::find(thing.id.parse()?)?.filter(|_| is_kept) {
            Some(brand) => gone.leave(thing, &name_of(&brand.name, "brand"), None)?,
            None => {
                gone.unregister(thing)?;
                brands::drop_rows(thing.id.parse()?)?;
            }
        }
    }
    Ok(())
}

fn handed_over(thing: &Decided) -> Result<()> {
    let id: Id = thing.id().parse()?;
    let sql = match thing.kind() {
        "form" => r#"UPDATE "form" SET "owner" = $2 WHERE "id" = $1"#,
        "brand" => r#"UPDATE "brand" SET "owner" = $2 WHERE "id" = $1"#,
        "results" | "sheet" | "office" => return Ok(()),
        kind => return Err(Error::internal(format!("no kind {kind}"))),
    };
    if let Some(person) = thing.new_owner()? {
        statement(sql).bind(id).bind(person).execute()?;
    }
    Ok(())
}

fn deleted(thing: &Decided) -> Result<()> {
    let id: Id = thing.id().parse()?;
    match thing.kind() {
        "form" if Form::find(id)?.is_some() => forms::drop_rows(id),
        "brand" if Brand::find(id)?.is_some() => brands::drop_rows(id),
        "results" => forms::drop_answers(id),
        "form" | "brand" | "sheet" | "office" => Ok(()),
        kind => Err(Error::internal(format!("no kind {kind}"))),
    }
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
        GivenTo::TeamFolder(_) => let_go(gone, &things, true)?,
        _ => let_go(gone, &things, false)?,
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
