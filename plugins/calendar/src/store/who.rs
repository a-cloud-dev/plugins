use acloud::directory;
use acloud::prelude::*;

pub fn my_account() -> Result<Option<String>> {
    Ok(me()?.account)
}

pub fn accounts(people: &[&str]) -> Result<Vec<Option<String>>> {
    directory::accounts(people)
}
