use acloud::db::statement;
use acloud::pages::{Answer, redirect, show};
use acloud::prelude::*;

const LONGEST: usize = 100;
const LONGEST_NAME: usize = 1000;

#[acloud::view]
pub struct Pointed {
    pub file: String,
    pub name: String,
}

pub fn pointed(file: String, name: String) -> Result<Answer> {
    if file.is_empty()
        || file.len() > LONGEST
        || name.len() > LONGEST_NAME
        || !file
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || one == b'-')
    {
        return Err(Error::not_found());
    }
    let own = statement(
        r#"SELECT d."id" FROM "document" d JOIN "place" p ON p."id" = d."place"
           JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND p."person" = $1 AND w."file" = $2"#,
    )
    .bind(me()?.id)
    .bind(file.clone())
    .one::<(i64,)>()?;
    match own {
        Some((id,)) => Ok(redirect(format!("/?one={id}"))),
        None => show(&Pointed { file, name }),
    }
}
