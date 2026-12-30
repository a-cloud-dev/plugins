use std::collections::BTreeMap;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::files;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::attached::copied;
use crate::language::refuse;
use crate::paper::{Head, Item};
use crate::tables::{NewPicture, Picture};

const MOST_PICTURES: i64 = 400;
const AT_ONCE: i64 = 500;
const KEPT_IDLE: i64 = 20 * 3600;
const MOST_BYTES: u64 = 10 * 1024 * 1024;
const KINDS: [&str; 5] = [
    "image/png",
    "image/jpeg",
    "image/webp",
    "image/gif",
    "image/avif",
];

pub fn sound(sent: &[Blob]) -> Result<&Blob> {
    let Some(file) = sent.first() else {
        return Err(refuse("Choose a picture.", "Wähle ein Bild."));
    };
    if !KINDS.contains(&file.media_type.as_str()) || file.size > MOST_BYTES {
        return Err(refuse(
            "Take a PNG, JPEG, WebP, GIF or AVIF picture of up to 10 MB.",
            "Nimm ein Bild als PNG, JPEG, WebP, GIF oder AVIF mit höchstens 10 MB.",
        ));
    }
    Ok(file)
}

fn media_of(name: &str) -> &'static str {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    match ending.unwrap_or_default().to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "avif" => "image/avif",
        _ => "",
    }
}

pub fn from_files(file: &str) -> Result<Blob> {
    let entry = files::get(file)?;
    let mut content = entry.open()?;
    content.media_type = media_of(&entry.name).to_owned();
    sound(std::slice::from_ref(&content))?;
    copied(&entry.name, &content)
}

pub fn take(form: Id, sent: &[Blob]) -> Result<Id> {
    let file = sound(sent)?;
    if Picture::query().filter(Picture::FORM.eq(form)).count()? >= MOST_PICTURES {
        return Err(refuse(
            "This form holds no more pictures.",
            "Dieses Formular fasst keine weiteren Bilder.",
        ));
    }
    file.keep()?;
    let blob = file.id.clone();
    let new = NewPicture {
        form,
        blob,
        idle_since: None,
    };
    Ok(Picture::insert(new)?.id)
}

pub fn used(head: &Head, items: &[Item]) -> Vec<Id> {
    let inside = items.iter().filter_map(|item| item.picture);
    head.picture
        .into_iter()
        .chain(head.logo)
        .chain(inside)
        .collect()
}

pub fn check(form: Id, head: &Head, items: &[Item]) -> Result<()> {
    let used = used(head, items);
    if used.is_empty() {
        return Ok(());
    }
    let known = Picture::query().filter(Picture::FORM.eq(form)).all()?;
    if used.iter().all(|id| known.iter().any(|one| one.id == *id)) {
        Ok(())
    } else {
        Err(Error::not_found())
    }
}

pub fn shown(form: Id, answer: Answer) -> Result<Answer> {
    let held = Picture::query().filter(Picture::FORM.eq(form)).all()?;
    Ok(held.into_iter().fold(answer, |answer, one| {
        answer.kept_file(
            &format!("picture-{}", one.id),
            &one.blob,
            Presentation::Inline,
        )
    }))
}

pub fn copy(from: Id, to: Id, head: &mut Head, items: &mut [Item]) -> Result<()> {
    let used = used(head, items);
    let mut held = Picture::query().filter(Picture::FORM.eq(from)).all()?;
    held.retain(|one| used.contains(&one.id));
    let mut moved = BTreeMap::new();
    for one in held {
        let copy = NewPicture {
            form: to,
            blob: one.blob,
            idle_since: None,
        };
        moved.insert(one.id.get(), Picture::insert(copy)?.id);
    }
    let new = |id: Id| moved.get(&id.get()).copied();
    head.picture = head.picture.and_then(new);
    head.logo = head.logo.and_then(new);
    for item in items {
        item.picture = item.picture.and_then(new);
    }
    Ok(())
}

pub fn drop_all(form: Id) -> Result<()> {
    let only_here: Vec<(String,)> = statement(
        r#"SELECT DISTINCT "blob" FROM "picture" AS "mine" WHERE "form" = $1
           AND NOT EXISTS (SELECT 1 FROM "picture" AS "other"
                           WHERE "other"."blob" = "mine"."blob" AND "other"."form" <> $1)"#,
    )
    .bind(form)
    .rows()?;
    for (blob,) in only_here {
        blobs::release(&blob)?;
    }
    Ok(())
}

macro_rules! using {
    ($before:literal, $after:literal) => {
        concat!(
            $before,
            r#" (SELECT 1 FROM "form" AS "f" WHERE "f"."id" = "picture"."form" AND (
                "f"."head" ->> 'picture' = "picture"."id"::text
                OR "f"."head" ->> 'logo' = "picture"."id"::text
                OR EXISTS (SELECT 1 FROM jsonb_array_elements("f"."paper" -> 'items') AS "item"
                           WHERE "item" ->> 'picture' = "picture"."id"::text)))"#,
            $after
        )
    };
}

pub fn tidy() -> Result<()> {
    let now = Timestamp::now();
    statement(using!(
        r#"UPDATE "picture" SET "idle_since" = NULL WHERE "idle_since" IS NOT NULL AND EXISTS"#,
        ""
    ))
    .execute()?;
    statement(using!(
        r#"UPDATE "picture" SET "idle_since" = $1 WHERE "idle_since" IS NULL AND NOT EXISTS"#,
        ""
    ))
    .bind(now)
    .execute()?;
    let long_ago = Timestamp::from_unix_seconds(now.unix_seconds() - KEPT_IDLE);
    let idle: Vec<(Id, String)> = statement(
        r#"SELECT "id", "blob" FROM "picture" WHERE "idle_since" <= $1 ORDER BY "id" LIMIT $2"#,
    )
    .bind(long_ago)
    .bind(AT_ONCE)
    .rows()?;
    for (id, blob) in idle {
        Picture::delete(id)?;
        if Picture::query()
            .filter(Picture::BLOB.eq(blob.clone()))
            .count()?
            == 0
        {
            blobs::release(&blob)?;
        }
    }
    Ok(())
}
