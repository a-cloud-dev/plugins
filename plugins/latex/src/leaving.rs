use acloud::ErrorKind;
use acloud::db::statement;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;

use crate::access::{Role, belongs_to};
use crate::tables::Project;

const OWN: [&str; 4] = [
    "DELETE FROM mentioned WHERE person = $1",
    "DELETE FROM shelf WHERE person = $1",
    "DELETE FROM habit WHERE person = $1",
    "DELETE FROM kept_pdf WHERE person = $1",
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

fn settle(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    for thing in gone.things()? {
        let mut heirs = heirs(&thing, &given_to).into_iter();
        let is_given = loop {
            match heirs.next() {
                None => break false,
                Some(to) if hand_over(gone, &thing, &to)? => break true,
                Some(_) => {}
            }
        };
        if !is_given && thing.shares.is_empty() && !matches!(given_to, GivenTo::Person(_)) {
            gone.unregister(&thing)?;
            Project::delete(thing.id.parse()?)?;
        }
    }
    for own in OWN {
        statement(own).bind(gone.person().to_owned()).execute()?;
    }
    Ok(())
}

fn heirs(thing: &Thing, given_to: &GivenTo) -> Vec<String> {
    let chosen = match given_to {
        GivenTo::Person(id) => Some(id.clone()),
        _ => None,
    };
    let others = thing.shares.iter().filter_map(|share| {
        let may_share = Role::of(&share.actions) == Some(Role::Owner);
        match &share.grantee {
            Grantee::User(id) if may_share => Some(id.clone()),
            _ => None,
        }
    });
    chosen.into_iter().chain(others).collect()
}

fn hand_over(gone: &Farewell, thing: &Thing, to: &str) -> Result<bool> {
    match gone.hand_over(thing, to) {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
            acloud::log::warn!("project {} is not handed over: {}", thing.id, why.message());
            Ok(false)
        }
        Err(why) => Err(why),
        Ok(()) => {
            belongs_to(thing.id.parse()?, to)?;
            Ok(true)
        }
    }
}
