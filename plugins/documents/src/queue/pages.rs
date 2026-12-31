use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::take::release;
use crate::folded::folded;
use crate::opened::Opened;
use crate::pdf::{Place, Sight, Trouble};
use crate::source::opened;

const PIECE: usize = 700 * 1024;
const LONGEST: usize = 60_000;
const READ_AT_ONCE: u32 = 512 * 1024;

pub type Sure = Vec<(u32, u8)>;

#[data]
#[derive(Clone, Debug)]
pub struct Drawn {
    pub picture: String,
    pub width: usize,
    pub height: usize,
    pub size: usize,
    pub photo: Option<Place>,
}

pub fn whole(blob: &Blob) -> Result<Vec<u8>> {
    let size = usize::try_from(blob.size).unwrap_or_default();
    let mut bytes = Vec::with_capacity(size);
    while bytes.len() < size {
        let piece = blob.read(bytes.len() as u64, READ_AT_ONCE)?;
        if piece.is_empty() {
            break;
        }
        bytes.extend_from_slice(&piece);
    }
    Ok(bytes)
}

fn document(paper: i64, version: &str) -> Result<Option<Opened>> {
    let held = statement(r#"SELECT "file" FROM "paper" WHERE "id" = $1 AND "version" = $2"#)
        .bind(paper)
        .bind(version.to_owned())
        .one::<(String,)>()?;
    let Some((file,)) = held else {
        return Ok(None);
    };
    let entry = opened(&file)?;
    if entry.version != version {
        start_again(paper)?;
        return Ok(None);
    }
    let bytes = whole(&entry.blob)?;
    Opened::open(bytes)
        .map(Some)
        .map_err(|trouble| Error::internal(format!("a paper opened before is {trouble:?}")))
}

fn start_again(paper: i64) -> Result<()> {
    statement(
        r#"UPDATE "paper" SET "state" = 'waiting', "reason" = NULL, "pages" = 0, "due" = $2
           WHERE "id" = $1"#,
    )
    .bind(paper)
    .bind(Timestamp::now())
    .execute()
    .map(|_| ())
}

fn went_on(paper: i64) -> Result<()> {
    statement(r#"UPDATE "paper" SET "tries" = 0, "due" = $2 WHERE "id" = $1"#)
        .bind(paper)
        .bind(Timestamp::now())
        .execute()
        .map(|_| ())
}

fn shortened(text: &str) -> &str {
    &text[..text.floor_char_boundary(LONGEST)]
}

#[derive(Default)]
struct Kept<'a> {
    state: &'a str,
    text: &'a str,
    sure: Option<Sure>,
    codes: Option<String>,
}

fn keep(paper: i64, page: i64, kept: Kept<'_>) -> Result<()> {
    let Kept {
        state,
        text,
        sure,
        codes,
    } = kept;
    let text = shortened(text);
    statement(
        r#"INSERT INTO "sheet" ("paper", "number", "state", "text", "folded", "sure", "codes")
           SELECT "id", $2, $3, $4, $5, $6, $7 FROM "paper" WHERE "id" = $1
           ON CONFLICT ("paper", "number") DO UPDATE SET "state" = excluded."state",
               "text" = excluded."text", "folded" = excluded."folded",
               "sure" = excluded."sure", "codes" = excluded."codes""#,
    )
    .bind(paper)
    .bind(page)
    .bind(state.to_owned())
    .bind(text.to_owned())
    .bind(folded(text))
    .bind(sure.map(Json))
    .bind(codes)
    .execute()
    .map(|_| ())
}

pub fn words(paper: i64, version: &str, (from, many): (i64, i64)) -> Result<()> {
    let Some(document) = document(paper, version)? else {
        return Ok(());
    };
    for page in from..from + many {
        let sight = usize::try_from(page)
            .ok()
            .and_then(|page| document.look(page));
        let (state, text) = match sight {
            Some(Sight::Both(text)) if page == 0 => ("mark", text),
            Some(Sight::Text(text) | Sight::Both(text)) => ("text", text),
            Some(Sight::Scan { text, .. }) => ("scan", text),
            None => break,
        };
        let kept = Kept {
            state,
            text: &text,
            ..Kept::default()
        };
        keep(paper, page, kept)?;
    }
    went_on(paper)
}

pub fn picture(paper: i64, version: &str, page: i64) -> Result<Option<Drawn>> {
    forget_picture(paper)?;
    let Some(document) = document(paper, version)? else {
        return Ok(None);
    };
    let picture = match document.picture(usize::try_from(page).unwrap_or(usize::MAX)) {
        Ok(picture) => picture,
        Err(Trouble::TooLarge) => return photo(paper, version, page),
        Err(trouble) => {
            acloud::log::info!("a page has no picture to read: {trouble:?}");
            super::skip(paper, page)?;
            return Ok(None);
        }
    };
    drop(document);
    Ok(Some(Drawn {
        picture: stored(paper, &picture.grey)?,
        width: picture.width,
        height: picture.height,
        size: picture.grey.len(),
        photo: None,
    }))
}

fn stored(paper: i64, bytes: &[u8]) -> Result<String> {
    let blob = blobs::store("page", "application/octet-stream", bytes)?;
    statement(r#"UPDATE "paper" SET "picture" = $2 WHERE "id" = $1"#)
        .bind(paper)
        .bind(blob.id.clone())
        .execute()?;
    blob.keep()?;
    Ok(blob.id)
}

pub fn photo(paper: i64, version: &str, page: i64) -> Result<Option<Drawn>> {
    forget_picture(paper)?;
    let Some(document) = document(paper, version)? else {
        return Ok(None);
    };
    let Some((photo, place)) = document.photo(usize::try_from(page).unwrap_or(usize::MAX)) else {
        super::skip(paper, page)?;
        return Ok(None);
    };
    Ok(Some(Drawn {
        picture: stored(paper, &photo.bytes)?,
        width: place.width,
        height: place.height,
        size: photo.bytes.len(),
        photo: Some(place),
    }))
}

pub fn piece(picture: &str, number: u64) -> Result<String> {
    let blob = blobs::get(picture)?;
    let bytes = blob.read(number * PIECE as u64, PIECE as u32)?;
    Ok(STANDARD.encode(bytes))
}

#[data]
#[derive(Clone, Debug, Default)]
pub struct Said {
    pub text: String,
    pub sure: Sure,
    pub languages: Vec<String>,
    pub codes: Vec<String>,
}

pub fn read(paper: i64, version: &str, page: i64, said: Said) -> Result<()> {
    forget_picture(paper)?;
    let is_same = statement(
        r#"UPDATE "paper" SET "languages" = coalesce(nullif($3, ''), "languages") WHERE "id" = $1 AND "version" = $2 RETURNING "id""#,
    )
    .bind(paper)
    .bind(version.to_owned())
    .bind(said.languages.join(" "))
    .one::<(i64,)>()?;
    if is_same.is_none() {
        return Ok(());
    }
    let codes = said.codes.join(" ");
    if mark(paper, page, codes.clone())? {
        return went_on(paper);
    }
    let kept = Kept {
        state: "read",
        text: &said.text,
        sure: Some(said.sure),
        codes: Some(codes),
    };
    keep(paper, page, kept)?;
    went_on(paper)
}

pub fn skip(paper: i64, page: i64) -> Result<()> {
    forget_picture(paper)?;
    if mark(paper, page, String::new())? {
        return went_on(paper);
    }
    let kept = Kept {
        state: "failed",
        ..Kept::default()
    };
    keep(paper, page, kept)?;
    went_on(paper)
}

fn mark(paper: i64, page: i64, codes: String) -> Result<bool> {
    let marked = statement(
        r#"UPDATE "sheet" SET "state" = 'text', "codes" = $3
           WHERE "paper" = $1 AND "number" = $2 AND "state" = 'mark'"#,
    )
    .bind(paper)
    .bind(page)
    .bind(codes)
    .execute()?;
    Ok(marked > 0)
}

pub fn forget_picture(paper: i64) -> Result<()> {
    let held = statement(r#"SELECT "picture" FROM "paper" WHERE "id" = $1 FOR UPDATE"#)
        .bind(paper)
        .one::<(Option<String>,)>()?;
    if let Some((Some(picture),)) = held {
        release(&picture);
        statement(r#"UPDATE "paper" SET "picture" = NULL WHERE "id" = $1"#)
            .bind(paper)
            .execute()?;
    }
    Ok(())
}

pub fn fail(paper: i64, reason: &str) -> Result<()> {
    statement(r#"UPDATE "paper" SET "state" = $2, "reason" = $3, "tries" = 0 WHERE "id" = $1"#)
        .bind(paper)
        .bind("failed".to_owned())
        .bind(reason.to_owned())
        .execute()
        .map(|_| ())
}
