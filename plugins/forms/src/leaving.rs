use std::collections::BTreeMap;

use acloud::ErrorKind;
use acloud::db::{save, statement};
use acloud::farewell::{Decided, Farewell, GivenTo, Thing};
use acloud::prelude::*;

use crate::tables::{Approver, Brand, Form};
use crate::{approval, brands, finding, forms, turns};

const MOST_NAME: usize = 80;
const KINDS: [&str; 4] = ["form", "results", "sheet", "office"];
const HANDED: [&str; 2] = [
    r#"UPDATE "form" SET "owner" = $2 WHERE "owner" = $1"#,
    r#"UPDATE "brand" SET "owner" = $2 WHERE "owner" = $1"#,
];
const OWN: [&str; 2] = [
    r#"DELETE FROM "follower" WHERE "person" = $1"#,
    r#"UPDATE "crowd" SET "people" = "people" - $1 WHERE "people" ? $1"#,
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
    for sql in HANDED {
        statement(sql)
            .bind(gone.person().to_owned())
            .bind(to.to_owned())
            .execute()?;
    }
    save()?;
    for thing in things {
        match gone.hand_over(thing, to) {
            Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
                acloud::log::warn!("{} {} is not handed over", thing.kind, thing.id);
                gone.given_to()?;
                give_back(gone, thing, to)?;
            }
            done => done?,
        }
    }
    Ok(())
}

fn give_back(gone: &Farewell, thing: &Thing, from: &str) -> Result<()> {
    let sql = match thing.kind.as_str() {
        "form" => r#"UPDATE "form" SET "owner" = $2 WHERE "id" = $1 AND "owner" = $3"#,
        "brand" => r#"UPDATE "brand" SET "owner" = $2 WHERE "id" = $1 AND "owner" = $3"#,
        _ => return Ok(()),
    };
    statement(sql)
        .bind(thing.id.parse::<Id>()?)
        .bind(gone.person().to_owned())
        .bind(from.to_owned())
        .execute()?;
    save()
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
        if form.is_some() {
            forms::drop_rows(id.parse()?)?;
            save()?;
        }
        for part in lonely {
            gone.unregister(part)?;
        }
    }
    let brands = things.iter().filter(|thing| thing.kind == "brand");
    for thing in brands.filter(|thing| thing.shares.is_empty()) {
        match Brand::find(thing.id.parse()?)? {
            Some(brand) if is_kept => {
                gone.leave(thing, &name_of(&brand.name, "brand"), None)?;
                continue;
            }
            Some(brand) => {
                brands::drop_rows(brand.id)?;
                save()?;
            }
            None => {}
        }
        gone.unregister(thing)?;
    }
    Ok(())
}

fn handed_over(thing: &Decided) -> Result<()> {
    let id: Id = thing.id().parse()?;
    let Some(person) = thing.new_owner()? else {
        return Ok(());
    };
    let sql = match thing.kind() {
        "form" => r#"UPDATE "form" SET "owner" = $2 WHERE "id" = $1"#,
        "brand" => r#"UPDATE "brand" SET "owner" = $2 WHERE "id" = $1"#,
        "sheet" => return find_again(id),
        "results" | "office" => return Ok(()),
        kind => return Err(Error::internal(format!("no kind {kind}"))),
    };
    statement(sql).bind(id).bind(person).execute()?;
    if thing.kind() == "form" {
        find_again(id)?;
    }
    Ok(())
}

fn find_again(id: Id) -> Result<()> {
    Form::find(id)?.map_or(Ok(()), |form| finding::write(&form))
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

fn is_left_undecided(form: &Form) -> Result<bool> {
    let is_alone = form.rules.approval && approval::approvers(form.id)?.is_empty();
    Ok(is_alone || !turns::left(form.id)?.is_empty())
}

fn stop_deciding(person: &str) -> Result<()> {
    approval::decides_no_more(person)?;
    let held = Approver::query()
        .filter(Approver::PERSON.eq(person.to_owned()))
        .order_by("id")
        .all()?;
    for one in held {
        let form = Form::get(one.form)?;
        Approver::delete(one.id)?;
        if form.owner != person && is_left_undecided(&form)? {
            turns::tell_owner(&form)?;
        }
        save()?;
    }
    Ok(())
}

fn settle(gone: &Farewell) -> Result<()> {
    let things = gone.things()?;
    let settled = match gone.given_to()? {
        GivenTo::Person(to) => hand_over(gone, &things, &to),
        GivenTo::TeamFolder(_) => let_go(gone, &things, true),
        _ => let_go(gone, &things, false),
    };
    if !matches!(&settled, Err(why) if why.kind() == ErrorKind::Limit) {
        settled?;
        return forget(gone.person());
    }
    forget(gone.person())?;
    settled
}

fn forget(person: &str) -> Result<()> {
    stop_deciding(person)?;
    for sql in OWN {
        statement(sql).bind(person.to_owned()).execute()?;
    }
    save()
}
