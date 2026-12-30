use acloud::db::statement;
use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};

use crate::albums;

const MOST: u32 = 200;

fn entry(album: i64, name: &str) -> Entry {
    Entry {
        id: format!("album-{album}"),
        about: vec![albums::subject(album)],
        title: name.to_owned(),
        text: String::new(),
        path: format!("/albums/{album}"),
        changed_at: Timestamp::now(),
    }
}

pub fn put(album: i64, name: &str) -> Result<()> {
    search::put(&[entry(album, name)])
}

pub fn remove(album: i64) -> Result<()> {
    search::remove(&[format!("album-{album}")])
}

pub fn everything(after: Option<String>, limit: u32) -> Result<Batch> {
    let most = limit.clamp(1, MOST);
    let after = after.and_then(|id| id.parse::<i64>().ok());
    let albums: Vec<(Id, String)> =
        statement(r#"SELECT "id", "name" FROM "album" WHERE "id" > $1 ORDER BY "id" LIMIT $2"#)
            .bind(after.unwrap_or_default())
            .bind(i64::from(most))
            .rows()?;
    let is_full = albums.len() == usize::try_from(most).unwrap_or(usize::MAX);
    let last = albums.last().map(|(id, _)| id.to_string());
    let entries = albums.iter();
    Ok(Batch {
        entries: entries.map(|(id, name)| entry(id.get(), name)).collect(),
        next: last.filter(|_| is_full),
    })
}
