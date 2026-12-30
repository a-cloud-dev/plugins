use acloud::farewell::{Farewell, GivenTo};
use acloud::prelude::*;

use crate::live;
use crate::tables::Teammate;
use crate::teams::owners;

pub fn farewell(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let chosen = match &given_to {
        GivenTo::Person(person) => Some(person.as_str()),
        _ => None,
    };
    let things = gone.things()?;
    for thing in things.iter().filter(|thing| thing.shares.is_empty()) {
        crate::messenger::closed(&thing.kind, &thing.id)?;
        gone.unregister(thing)?;
    }
    forget(gone.person(), chosen)
}

fn forget(person: &str, chosen: Option<&str>) -> Result<()> {
    crate::messenger::forget(person, chosen)?;
    pass_on(person, chosen)?;
    crate::programs::forget(person)?;
    crate::stations::forget(person)?;
    crate::lookout::forget(person)?;
    for forgotten in [
        r#"DELETE FROM "profile" WHERE "person" = $1"#,
        r#"DELETE FROM "pulse" WHERE "person" = $1"#,
        r#"DELETE FROM "placement" WHERE "person" = $1"#,
        r#"DELETE FROM "shelf" WHERE "person" = $1"#,
        r#"DELETE FROM "saved" WHERE "person" = $1"#,
        r#"DELETE FROM "follow" WHERE "person" = $1"#,
        r#"DELETE FROM "draft" WHERE "person" = $1"#,
        r#"DELETE FROM "wish" WHERE "person" = $1"#,
        r#"DELETE FROM "notice" WHERE "person" = $1"#,
        r#"DELETE FROM "teammate" WHERE "person" = $1"#,
        r#"DELETE FROM "seat" WHERE "person" = $1"#,
        r#"DELETE FROM "unheard" WHERE "person" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}

fn pass_on(person: &str, chosen: Option<&str>) -> Result<()> {
    let owned = Teammate::query()
        .filter(Teammate::PERSON.eq(person))
        .filter(Teammate::OWNER.eq(true))
        .all()?;
    for own in owned {
        if owners(own.team)? > 1 {
            continue;
        }
        let others = Teammate::query()
            .filter(Teammate::TEAM.eq(own.team))
            .filter(Teammate::PERSON.ne(person))
            .order_by(Teammate::ID)
            .all()?;
        let is_chosen = |mate: &Teammate| Some(mate.person.as_str()) == chosen;
        let heir = others.into_iter().rev().max_by_key(is_chosen);
        if let Some(heir) = heir {
            let person = heir.person.clone();
            Teammate {
                owner: true,
                ..heir
            }
            .update()?;
            live::inbox_changed(&person)?;
        }
    }
    Ok(())
}
