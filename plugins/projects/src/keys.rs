use acloud::prelude::*;

use crate::access;
use crate::tables::{NewWithoutKeys, WithoutKeys};

fn of(person: String) -> Result<Option<WithoutKeys>> {
    WithoutKeys::query()
        .filter(WithoutKeys::USER_ID.eq(person))
        .first()
}

pub fn are_on() -> Result<bool> {
    Ok(of(access::person())?.is_none())
}

pub fn turn(on: bool) -> Result<()> {
    let person = access::person();
    match (on, of(person.clone())?) {
        (true, Some(held)) => WithoutKeys::delete(held.id).map(drop),
        (false, None) => WithoutKeys::insert(NewWithoutKeys { user_id: person }).map(drop),
        _ => Ok(()),
    }
}
