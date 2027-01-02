mod events;
mod gone;
mod heard;
mod mine;
mod out;
mod reach;
mod rest;
mod sight;
mod walk;

use std::time::Duration;

use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::folded::folded;
use crate::format::{self, Format};
use crate::parts;

pub use gone::{is_gone, is_missing, lose, lose_file, tidy};
pub use mine::{fresh, look};
pub use out::take_out;
pub use reach::{REACH, Reach, begin, reach};
pub use sight::{may_see, opened, sight, still};
pub use walk::{is_full, keep_all, next, put_off, soon, walk};

pub const FOLDERS: &str = "folders";
pub const PAPERS: &str = "papers";
pub const MOST_DOCUMENTS: i64 = 20_000;
const SOON: Duration = Duration::from_secs(2);

fn never() -> Timestamp {
    Timestamp::from_unix_seconds(0)
}

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Added {
    New,
    Known,
}

pub fn add(folder: &str) -> Result<Added> {
    let person = me()?.id;
    let entry = files::get(folder)?;
    if !entry.is_folder() {
        return Err(Error::invalid("choose a folder"));
    }
    let known = statement(
        r#"SELECT count(*) FROM "place" p JOIN "source" s ON s."id" = p."source"
           WHERE p."person" = $1 AND p."folder" = $2 AND NOT s."is_out""#,
    )
    .bind(person.clone())
    .bind(entry.id.clone())
    .one::<(i64,)>()?;
    if known.is_some_and(|(count,)| count > 0) {
        look_again()?;
        return Ok(Added::Known);
    }
    let source = statement(
        r#"INSERT INTO "source" ("person", "folder", "name", "run", "is_open", "due")
           VALUES ($1, $2, $3, 0, false, $4)
           ON CONFLICT ("person", "folder") DO UPDATE SET "is_out" = false, "is_open" = false,
               "due" = excluded."due", "walked" = NULL, "since" = NULL
           RETURNING "id", "run""#,
    )
    .bind(person.clone())
    .bind(entry.id.clone())
    .bind(entry.name.clone())
    .bind(Timestamp::now())
    .one::<(i64, i64)>()?;
    if let Some((source, run)) = source {
        let place = walk::Found {
            source,
            person: &person,
            parent: None,
            run,
        };
        place.keep(&entry, &entry.name)?;
    }
    parts::tell(FOLDERS, "")?;
    Ok(Added::New)
}

pub fn drop_unheld() -> Result<()> {
    statement(
        r#"DELETE FROM "paper" WHERE NOT EXISTS
           (SELECT 1 FROM "document" WHERE "document"."paper" = "paper"."id")"#,
    )
    .execute()
    .map(|_| ())
}

pub fn look_again() -> Result<()> {
    statement(r#"UPDATE "source" SET "due" = least("due", $1) WHERE NOT "is_out""#)
        .bind(Timestamp::now().plus(SOON))
        .execute()?;
    parts::tell(FOLDERS, "")
}

fn format_of(entry: &Entry) -> Option<Format> {
    format::of(&entry.name, &entry.media_type).filter(|_| !entry.is_folder())
}

fn is_read(entry: &Entry) -> bool {
    format_of(entry).is_some()
}

fn keep_paper(entry: &Entry, person: &str) -> Result<Option<i64>> {
    let kept = statement(
        r#"WITH "old" AS (UPDATE "document" SET "changed" = $8 FROM "paper" w
               WHERE w."id" = "document"."paper" AND w."file" = $1 AND w."version" NOT IN ($2, ''))
           INSERT INTO "paper" ("file", "version", "name", "folded", "size", "changed",
                                "state", "turn", "due", "tries", "pages", "wordless")
           VALUES ($1, $2, $3, $4, $5, $6, 'waiting',
                   (SELECT count(*) FROM "document" d JOIN "paper" w ON w."id" = d."paper"
                    WHERE d."person" = $7 AND w."state" = 'waiting'), $8, 0, 0, $9)
           ON CONFLICT ("file") DO UPDATE SET
               "name" = excluded."name", "folded" = excluded."folded",
               "size" = excluded."size", "changed" = excluded."changed",
               "state" = CASE WHEN "paper"."version" = excluded."version"
                              THEN "paper"."state" ELSE 'waiting' END,
               "pages" = CASE WHEN "paper"."version" = excluded."version"
                              THEN "paper"."pages" ELSE 0 END,
               "reason" = CASE WHEN "paper"."version" = excluded."version"
                               THEN "paper"."reason" END,
               "tries" = CASE WHEN "paper"."version" = excluded."version"
                              THEN "paper"."tries" ELSE 0 END,
               "due" = CASE WHEN "paper"."version" = excluded."version"
                            THEN "paper"."due" ELSE excluded."due" END,
               "wordless" = CASE WHEN "paper"."version" = excluded."version"
                                 THEN "paper"."wordless" ELSE excluded."wordless" END,
               "version" = excluded."version"
           RETURNING "id""#,
    )
    .bind(entry.id.clone())
    .bind(entry.version.clone())
    .bind(entry.name.clone())
    .bind(folded(&entry.name))
    .bind(i64::try_from(entry.size).unwrap_or(i64::MAX))
    .bind(entry.changed_at)
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .bind(format_of(entry) == Some(Format::Picture))
    .one::<(i64,)>()?;
    Ok(kept.map(|(id,)| id))
}
