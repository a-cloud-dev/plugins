use std::collections::BTreeMap;
use std::io::{self, BufRead, Read as _};

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::{Export, MOST_BYTES, Writing, broken};
use crate::pack::copied;
use crate::shelf::Hit;
use crate::source::is_missing;

const MOST_FILES: usize = 60;
const PART_BYTES: i64 = 30 * 1024 * 1024;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub document: i64,
    pub size: u64,
    pub sum: u32,
}

pub enum Taken {
    Files(Vec<Hit>),
    Part(Blob, Vec<Piece>),
}

pub fn parts_of(sized: &[(i64, i64)]) -> Vec<Vec<i64>> {
    let mut parts: Vec<Vec<i64>> = Vec::new();
    let mut held = 0;
    for (id, size) in sized {
        match parts.last_mut() {
            Some(part) if part.len() < MOST_FILES && held + size <= PART_BYTES => {
                part.push(*id);
                held += size;
            }
            _ => {
                parts.push(vec![*id]);
                held = *size;
            }
        }
    }
    parts
}

impl Taken {
    pub fn each(
        self,
        mut take: impl FnMut(i64, &mut dyn BufRead, Option<u32>) -> Result<()>,
    ) -> Result<()> {
        match self {
            Self::Files(hits) => {
                for hit in hits {
                    match files::open(&hit.file) {
                        Ok(blob) => take(hit.id, &mut blob.reader(), None)?,
                        Err(error) if is_missing(&error) => {}
                        Err(error) => return Err(error),
                    }
                }
            }
            Self::Part(blob, pieces) => {
                let mut reader = blob.reader();
                for piece in pieces {
                    let mut content = (&mut reader).take(piece.size);
                    take(piece.document, &mut content, Some(piece.sum))?;
                    io::copy(&mut content, &mut io::sink()).map_err(broken)?;
                }
            }
        }
        Ok(())
    }
}

pub fn note(person: &str, blob: &Blob, pieces: Vec<Piece>) -> Result<i64> {
    let noted = statement(
        r#"INSERT INTO "bundle" ("person", "blob", "pieces", "made") VALUES ($1, $2, $3, $4)
           RETURNING "id""#,
    )
    .bind(person.to_owned())
    .bind(blob.id.clone())
    .bind(Json(pieces))
    .bind(Timestamp::now())
    .one::<(i64,)>()?;
    noted.map(|(id,)| id).ok_or_else(Error::not_found)
}

pub fn gather(export: &Export) -> Result<i64> {
    let hits = export.hits()?;
    if hits.is_empty() || hits.len() > MOST_FILES {
        return Err(Error::invalid("a part has 1 to 60 documents"));
    }
    let mut upload = Writing(blobs::create("part", "application/octet-stream")?);
    let mut pieces = Vec::new();
    Taken::Files(hits).each(|document, content, _| {
        let (sum, size) = copied(content, &mut upload, None).map_err(broken)?;
        pieces.push(Piece {
            document,
            size,
            sum,
        });
        Ok(())
    })?;
    let blob = upload.0.finish()?;
    blob.keep()?;
    note(&me()?.id, &blob, pieces)
}

pub fn held(person: &str, parts: &[i64]) -> Result<Vec<Taken>> {
    let rows: Vec<(i64, String, Json<Vec<Piece>>)> = statement(
        r#"SELECT "id", "blob", "pieces" FROM "bundle" WHERE "person" = $1
             AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(parts.to_vec()))
    .rows()?;
    let mut rows: BTreeMap<i64, (String, Vec<Piece>)> = rows
        .into_iter()
        .map(|(id, blob, Json(pieces))| (id, (blob, pieces)))
        .collect();
    let mut room = u64::try_from(MOST_BYTES).unwrap_or_default();
    let mut taken = Vec::new();
    for id in parts {
        let (blob, pieces) = rows.remove(id).ok_or_else(Error::not_found)?;
        let blob = blobs::get(&blob)?;
        room = room
            .checked_sub(blob.size)
            .ok_or_else(|| Error::invalid("this is too much at once"))?;
        taken.push(Taken::Part(blob, pieces));
    }
    Ok(taken)
}

#[cfg(test)]
mod tests {
    use super::{PART_BYTES, parts_of};

    #[test]
    fn a_part_has_no_more_files_and_bytes_than_go_at_once() {
        let small: Vec<(i64, i64)> = (0..130).map(|id| (id, 10)).collect();
        let parts = parts_of(&small);
        let counts: Vec<usize> = parts.iter().map(Vec::len).collect();
        assert_eq!(counts, [60, 60, 10]);
        assert_eq!(parts[2][0], 120);
        let large = [(1, PART_BYTES), (2, 1), (3, PART_BYTES * 3), (4, 1)];
        assert_eq!(parts_of(&large), [vec![1], vec![2], vec![3], vec![4]]);
        assert!(parts_of(&[]).is_empty());
    }
}
