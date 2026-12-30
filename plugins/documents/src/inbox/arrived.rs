use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

use crate::shelf::{Group, label, put_tag};

const BY_THE_WAY: [&str; 2] = ["thumbs.db", "desktop.ini"];

pub fn is_other(entry: &Entry) -> bool {
    let name = entry.name.to_lowercase();
    !entry.is_folder() && !name.starts_with('.') && !BY_THE_WAY.contains(&name.as_str())
}

fn put_inbox_tag(person: &str, place: i64, new: &[i64]) -> Result<()> {
    let tag = statement(
        r#"SELECT l."id" FROM "label" l JOIN "place" p ON p."person" = l."person"
           JOIN "source" s ON s."id" = p."source"
           WHERE l."person" = $1 AND l."is_inbox" AND p."id" = $2 AND s."walked" IS NOT NULL"#,
    )
    .bind(person.to_owned())
    .bind(place)
    .one::<(i64,)>()?;
    if let Some((tag,)) = tag {
        put_tag(person, new, tag)?;
    }
    Ok(())
}

pub fn arrived(person: &str, place: i64, new: &[i64]) -> Result<()> {
    if new.is_empty() {
        return Ok(());
    }
    put_inbox_tag(person, place, new)?;
    let inner = statement(
        r#"SELECT substr(p."name", length(b."name") + 4) FROM "desk" k
           JOIN "place" b ON b."person" = k."person" AND b."folder" = k."folder"
           JOIN "place" p ON p."source" = b."source" AND p."person" = k."person"
           WHERE k."person" = $1 AND k."tags" AND p."id" = $2 AND NOT p."mixed"
             AND starts_with(p."name", concat(b."name", ' / '))"#,
    )
    .bind(person.to_owned())
    .bind(place)
    .one::<(String,)>()?;
    let Some((inner,)) = inner else {
        return Ok(());
    };
    for name in inner.split(" / ") {
        match label(person, Group::Tag, name) {
            Ok(Some(tag)) => {
                put_tag(person, new, tag)?;
            }
            Ok(None) => {}
            Err(error) if matches!(error.kind(), acloud::ErrorKind::Invalid) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
