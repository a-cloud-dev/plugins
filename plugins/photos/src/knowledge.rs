use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

pub const FINDER: &str = "finder";
pub const KNOWER: &str = "knower";
const PIECE: u32 = 700 * 1024;
const LARGEST: u64 = 16 * 1024 * 1024;
const SUMS: &str = include_str!("../models/models.sha256");

fn sum_of(blob: &Blob) -> Result<String> {
    let mut sum = Sha256::new();
    let mut at = 0;
    while at < blob.size {
        let piece = blob.read(at, PIECE)?;
        if piece.is_empty() {
            break;
        }
        sum.update(&piece);
        at += piece.len() as u64;
    }
    let sum = sum.finalize();
    Ok(sum.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn wanted() -> impl Iterator<Item = (&'static str, &'static str)> {
    SUMS.lines().filter_map(|line| {
        let (sum, file) = line.split_once("  ")?;
        Some((file.strip_suffix(".bin")?, sum))
    })
}

pub fn take(blob: &Blob) -> Result<()> {
    let refused = || Error::invalid("this is not what the app needs to know faces");
    if blob.size > LARGEST {
        return Err(refused());
    }
    let sum = sum_of(blob)?;
    let (name, _) = wanted().find(|(_, one)| *one == sum).ok_or_else(refused)?;
    let before: Option<(String, String)> =
        statement(r#"SELECT "blob", "sum" FROM "knowledge" WHERE "name" = $1 FOR UPDATE"#)
            .bind(name.to_owned())
            .one()?;
    if before.as_ref().is_some_and(|(_, held)| *held == sum) {
        return Ok(());
    }
    blob.keep()?;
    statement(
        r#"INSERT INTO "knowledge" ("name", "sum", "blob") VALUES ($1, $2, $3)
           ON CONFLICT ("name") DO UPDATE SET "sum" = excluded."sum", "blob" = excluded."blob""#,
    )
    .bind(name.to_owned())
    .bind(sum)
    .bind(blob.id.clone())
    .execute()?;
    match before {
        Some((old, _)) => blobs::release(&old),
        None => Ok(()),
    }
}

pub fn is_whole() -> Result<bool> {
    let held: Vec<(String, String)> =
        statement(r#"SELECT "name", "sum" FROM "knowledge""#).rows()?;
    Ok(wanted().all(|(name, sum)| held.iter().any(|(one, held)| one == name && held == sum)))
}

pub fn piece(name: &str, number: u64) -> Result<String> {
    let held: Option<(String,)> = statement(r#"SELECT "blob" FROM "knowledge" WHERE "name" = $1"#)
        .bind(name.to_owned())
        .one()?;
    let (blob,) = held.ok_or_else(|| Error::internal("this knowledge is missing"))?;
    piece_of(&blobs::get(&blob)?, number)
}

pub fn piece_of(blob: &Blob, number: u64) -> Result<String> {
    let at = number * u64::from(PIECE);
    if at >= blob.size {
        return Ok(String::new());
    }
    Ok(STANDARD.encode(blob.read(at, PIECE)?))
}
