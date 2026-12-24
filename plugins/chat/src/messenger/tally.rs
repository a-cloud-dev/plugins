use acloud::prelude::*;

pub struct Numbers {
    next: i64,
}

impl Numbers {
    pub fn take(&mut self) -> i64 {
        let number = self.next;
        self.next += 1;
        number
    }
}

pub fn reserve(count: usize) -> Result<Numbers> {
    let count = i64::try_from(count).map_err(Error::internal)?;
    let last: Option<(i64,)> = acloud::db::statement(
        r#"INSERT INTO "tally" ("name", "value") VALUES ('changes', $1)
            ON CONFLICT ("name") DO UPDATE SET "value" = "tally"."value" + excluded."value"
            RETURNING "value""#,
    )
    .bind(count)
    .one()?;
    let (last,) = last.ok_or_else(|| Error::internal("no number was given"))?;
    Ok(Numbers {
        next: last - count + 1,
    })
}

pub fn one() -> Result<i64> {
    Ok(reserve(1)?.take())
}
