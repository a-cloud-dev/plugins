use std::io::{Read, Seek, SeekFrom};
use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use sha2::{Digest, Sha256};

use crate::content::Content;
use crate::tables::Photo;
use crate::{glance, likeness, open};

const CLAIM: Duration = Duration::from_secs(120);
const LONG_CLAIM: Duration = Duration::from_secs(1_800);
const AT_ONCE: i64 = 20;
const MOST_TRIES: i32 = 3;
const PART: u64 = 4 * 1024 * 1024;

pub fn claim() -> Result<Vec<i64>> {
    let now = Timestamp::now();
    let taken: Vec<(i64, String, String)> = statement(
        r#"UPDATE "photo" SET "due" = $1, "tries" = "tries" + 1, "compared" = "tries" >= $4
           WHERE "id" IN (SELECT "id" FROM "photo" WHERE "state" = 'read' AND "gone" IS NULL AND NOT "compared"
                          AND "due" <= $2 ORDER BY "due", "id" LIMIT $3 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "person", "file""#,
    )
    .bind(now.plus(CLAIM))
    .bind(now)
    .bind(AT_ONCE)
    .bind(MOST_TRIES - 1)
    .rows()?;
    open::for_owners(taken)
}

fn printed(photo: &Photo) -> Result<Vec<u8>> {
    if !glance::is_worth_a_look(&photo.media_type, photo.size) || photo.height < 1 {
        return Ok(Vec::new());
    }
    let mut content = Vec::new();
    Content::of(&files::open(&photo.file)?).read_to_end(&mut content)?;
    let shape = f64::from(photo.width) / f64::from(photo.height);
    Ok(likeness::of_whole(&content, shape).unwrap_or_default())
}

pub fn print(id: i64) -> Result<()> {
    let Some(photo) = Photo::query().filter(Photo::ID.eq(id)).first()? else {
        return Ok(());
    };
    let print = printed(&photo)?;
    statement(
        r#"UPDATE "photo" SET "print" = $1, "compared" = true, "tries" = 0, "due" = $2
           WHERE "id" = $3 AND "version" = $4 AND "state" = 'read'"#,
    )
    .bind(print)
    .bind(Timestamp::now())
    .bind(id)
    .bind(photo.version)
    .execute()?;
    Ok(())
}

pub fn claim_same_size() -> Result<Option<i64>> {
    let now = Timestamp::now();
    let taken: Option<(i64, String, String)> = statement(
        r#"UPDATE "photo" SET "due" = $1, "tries" = "tries" + 1
           WHERE "id" = (SELECT "id" FROM "photo" WHERE "state" = 'read' AND "gone" IS NULL AND "compared"
                         AND "sum" = '' AND "tries" < $3 AND "due" <= $2 AND EXISTS (
                             SELECT 1 FROM "photo" AS "other"
                             WHERE "other"."person" = "photo"."person"
                             AND "other"."size" = "photo"."size" AND "other"."id" <> "photo"."id"
                             AND "other"."state" = 'read')
                         ORDER BY "id" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "person", "file""#,
    )
    .bind(now.plus(LONG_CLAIM))
    .bind(now)
    .bind(MOST_TRIES)
    .one()?;
    let open = open::for_owners(taken.into_iter().collect())?;
    Ok(open.first().copied())
}

pub fn add_up(id: i64, part: u64, before: &str) -> Result<Option<String>> {
    let Some(photo) = Photo::query().filter(Photo::ID.eq(id)).first()? else {
        return Ok(None);
    };
    let entry = files::get(&photo.file)?;
    if entry.version != photo.version {
        return Ok(None);
    }
    let start = part * PART;
    let blob = files::open(&photo.file)?;
    let mut content = Content::of(&blob);
    content.seek(SeekFrom::Start(start))?;
    let mut sum = Sha256::new();
    sum.update(before.as_bytes());
    let mut piece = vec![0; 64 * 1024];
    let mut content = content.take(PART);
    loop {
        let length = content.read(&mut piece)?;
        if length == 0 {
            break;
        }
        sum.update(&piece[..length]);
    }
    let sum = STANDARD_NO_PAD.encode(sum.finalize());
    if start + PART < blob.size {
        return Ok(Some(sum));
    }
    statement(r#"UPDATE "photo" SET "sum" = $1 WHERE "id" = $2 AND "version" = $3"#)
        .bind(sum)
        .bind(id)
        .bind(photo.version)
        .execute()?;
    Ok(None)
}
