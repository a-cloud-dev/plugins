use acloud::db::statement;
use acloud::prelude::*;

pub const IS_OFFERED: bool = offered(cfg!(debug_assertions), option_env!("PHOTOS_FACES"));

const fn offered(is_tested: bool, wished: Option<&str>) -> bool {
    match wished {
        Some(wish) => is_tested || matches!(wish.as_bytes(), b"1"),
        None => is_tested,
    }
}

pub fn is_given(person: &str) -> Result<bool> {
    let given: Option<(i64,)> = statement(r#"SELECT 1::bigint FROM "consent" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .one()?;
    Ok(given.is_some())
}

pub fn give() -> Result<()> {
    if !IS_OFFERED {
        return Err(Error::not_found());
    }
    statement(
        r#"INSERT INTO "consent" ("person", "since") VALUES ($1, $2) ON CONFLICT DO NOTHING"#,
    )
    .bind(me()?.id)
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn take_back(person: &str) -> Result<()> {
    for table in [
        r#"DELETE FROM "consent" WHERE "person" = $1"#,
        r#"DELETE FROM "someone" WHERE "owner" = $1"#,
        r#"DELETE FROM "looked" WHERE "photo" IN (SELECT "id" FROM "photo" WHERE "person" = $1)"#,
    ] {
        statement(table).bind(person.to_owned()).execute()?;
    }
    Ok(())
}

pub fn require() -> Result<String> {
    let person = me()?.id;
    if holds(&person)? {
        Ok(person)
    } else {
        Err(Error::not_found())
    }
}

pub fn holds(person: &str) -> Result<bool> {
    let held: Option<(i64,)> =
        statement(r#"SELECT 1::bigint FROM "consent" WHERE "person" = $1 FOR UPDATE"#)
            .bind(person.to_owned())
            .one()?;
    Ok(held.is_some())
}

#[cfg(test)]
mod tests {
    use super::offered;

    #[test]
    fn a_version_for_everyone_has_no_faces_unless_the_builder_says_so() {
        assert!(!offered(false, None));
        assert!(!offered(false, Some("")));
        assert!(!offered(false, Some("0")));
        assert!(offered(false, Some("1")));
        assert!(offered(true, None));
    }
}
