use acloud::farewell::{Decided, Farewell, GivenTo, Thing};
use acloud::prelude::*;
use acloud::{ErrorKind, db, live};

use crate::state::{self, Look};
use crate::tables::{Chart, Holder};
use crate::{filed, find, import, offered, profile};

const KIND: &str = "chart";
const NOTED: &str = r#"SELECT "id", "before", "after" FROM
    (SELECT *, sum(100 + coalesce(octet_length("before"::text), 0) + octet_length("after"::text))
       OVER (ORDER BY "id") AS "size"
     FROM (SELECT "id", "before", "after" FROM "change"
       WHERE "id" > $1 AND ("before"::text LIKE $2 OR "after"::text LIKE $2)
       ORDER BY "id" LIMIT 100) AS "next") AS "sized"
    WHERE "size" <= 400000 ORDER BY "id""#;
const CLEANED: &str = r#"UPDATE "change" SET "before" = $2, "after" = $3 WHERE "id" = $1"#;
const VACATED: &str = r#"UPDATE "seat" SET "place" = CASE WHEN "place" = '' THEN $2 ELSE "place" END,
    "title" = $3, "department" = $4 WHERE "id" = $1"#;

pub fn farewell(gone: &Farewell) -> Result<()> {
    let person = gone.person();
    vacate(person)?;
    forget_waiting(person)?;
    clean_history(person)?;
    profile::forget(person)?;
    import::drop_of(person)?;
    offered::drop_of(person)?;
    filed::forget(person)?;
    charts(gone)
}

fn vacate(person: &str) -> Result<()> {
    loop {
        let held = Holder::query()
            .filter(Holder::PERSON.eq(person.to_owned()))
            .order_by("id")
            .page(Page::default())
            .all()?;
        if held.is_empty() {
            return Ok(());
        }
        held.into_iter().try_for_each(leave)?;
    }
}

fn leave(holder: Holder) -> Result<()> {
    let chart = Chart::get(holder.chart)?;
    let seat = holder.seat.get();
    let look = state::one(chart.id, seat)?;
    let title = if look.title.is_empty() {
        "?".to_owned()
    } else {
        look.title
    };
    db::statement(VACATED)
        .bind(holder.seat)
        .bind(holder.place)
        .bind(title)
        .bind(look.department)
        .execute()?;
    Holder::delete(holder.id)?;
    find::renew(&chart, &state::some(chart.id, &[seat])?)?;
    live::changed(&chart)?;
    db::save()
}

fn without(look: &mut Look, person: &str) {
    look.holders
        .retain(|one| one.person.as_deref() != Some(person));
}

fn clean_history(person: &str) -> Result<()> {
    let wanted = format!("%\"person\": \"{person}\"%");
    let mut after = Id::from(0);
    loop {
        let rows: Vec<(Id, Option<Json<Look>>, Json<Look>)> = db::statement(NOTED)
            .bind(after)
            .bind(wanted.clone())
            .rows()?;
        if rows.is_empty() {
            return Ok(());
        }
        for (id, mut before, mut now) in rows {
            after = id;
            if let Some(look) = &mut before {
                without(&mut look.0, person);
            }
            without(&mut now.0, person);
            let cleaned = db::statement(CLEANED).bind(id).bind(before).bind(now);
            cleaned.execute()?;
        }
        db::save()?;
    }
}

fn forget_waiting(person: &str) -> Result<()> {
    let named = r#"DELETE FROM "planned" WHERE "patch"::text LIKE $1"#;
    db::statement(named)
        .bind(format!("%\"person\": \"{person}\"%"))
        .execute()
        .map(drop)
}

fn charts(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    for thing in gone.things()? {
        if thing.kind != KIND {
            continue;
        }
        let id = Id::from(thing.id.parse::<i64>()?);
        match &given_to {
            GivenTo::Person(to) => hand_over(gone, &thing, id, to)?,
            GivenTo::Nobody if thing.shares.is_empty() => {
                drop_chart(id)?;
                gone.unregister(&thing)?;
            }
            _ => leave_alone(gone, &thing, id)?,
        }
    }
    Ok(())
}

fn leave_alone(gone: &Farewell, thing: &Thing, id: Id) -> Result<()> {
    if !thing.shares.is_empty() {
        return Ok(());
    }
    let Some(chart) = Chart::find(id)? else {
        return gone.unregister(thing);
    };
    match gone.leave(thing, &chart.name, None) {
        Err(why) if why.kind() == ErrorKind::Conflict => {
            log::warn!("a chart is not left: {}", why.message());
            Ok(())
        }
        done => done,
    }
}

fn chart_of(thing: &Decided) -> Result<Id> {
    match thing.kind() {
        KIND => Ok(thing.id().parse()?),
        kind => Err(Error::internal(format!("nothing is known of a {kind}"))),
    }
}

pub fn handed_over(thing: &Decided) -> Result<()> {
    let id = chart_of(thing)?;
    let Some(owner) = thing.new_owner()? else {
        return Ok(());
    };
    belongs_to(id, &owner)?;
    let Some(chart) = Chart::find(id)? else {
        return Ok(());
    };
    find::again(&chart)?;
    live::changed(&chart)
}

pub fn deleted(thing: &Decided) -> Result<()> {
    drop_chart(chart_of(thing)?)
}

fn drop_chart(id: Id) -> Result<()> {
    if Chart::find(id)?.is_none() {
        return Ok(());
    }
    import::drop_all(id)?;
    offered::drop_all(id)?;
    Chart::delete(id)?;
    db::save()
}

fn belongs_to(id: Id, person: &str) -> Result<()> {
    if let Some(mut chart) = Chart::find(id)?.filter(|chart| chart.owner != person) {
        person.clone_into(&mut chart.owner);
        chart.update()?;
        db::save()?;
    }
    Ok(())
}

fn hand_over(gone: &Farewell, thing: &Thing, id: Id, to: &str) -> Result<()> {
    belongs_to(id, to)?;
    match gone.hand_over(thing, to) {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
            log::warn!("a chart is not handed over: {}", why.message());
            gone.given_to()?;
            belongs_to(id, gone.person())?;
            leave_alone(gone, thing, id)
        }
        done => done,
    }
}
