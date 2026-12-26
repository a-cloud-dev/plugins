use std::collections::BTreeMap;

use acloud::prelude::*;

pub struct Numbers {
    next: i64,
}

impl Numbers {
    pub fn first() -> Self {
        Self { next: 1 }
    }

    pub fn take(&mut self) -> i64 {
        let number = self.next;
        self.next += 1;
        number
    }
}

pub fn reserve(room: &str, count: usize) -> Result<Numbers> {
    let count = i64::try_from(count).map_err(Error::internal)?;
    let last: Option<(i64,)> = acloud::db::statement(
        r#"UPDATE "conversation" SET "last" = "last" + $2 WHERE "room" = $1 RETURNING "last""#,
    )
    .bind(room.to_owned())
    .bind(count)
    .one()?;
    let (last,) = last.ok_or_else(Error::not_found)?;
    Ok(Numbers {
        next: last - count + 1,
    })
}

pub fn reserve_each<'a>(
    rooms: impl Iterator<Item = &'a str>,
) -> Result<BTreeMap<&'a str, Numbers>> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for room in rooms {
        *counts.entry(room).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(room, count)| Ok((room, reserve(room, count)?)))
        .collect()
}

pub fn hold(room: &str) -> Result<()> {
    reserve(room, 0).map(drop)
}
