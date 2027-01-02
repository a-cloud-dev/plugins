use acloud::db::statement;
use acloud::prelude::*;

use crate::pieces::by_many;
use crate::queue::Sure;
use crate::source::{fresh, may_see, still};

const SHOWN: i64 = 60_000;
const DOUBT: u8 = 80;

#[data]
pub struct Page {
    pub number: i64,
    pub text: String,
    pub scanned: bool,
    pub unread: bool,
}

#[data]
pub struct Text {
    pub pages: Vec<Page>,
    pub more: Option<i64>,
}

pub fn paper_of(document: i64) -> Result<i64> {
    let held = statement(
        r#"SELECT w."id", w."file" FROM "document" d JOIN "place" p ON p."id" = d."place"
           JOIN "paper" w ON w."id" = d."paper"
           WHERE d."id" = $1 AND d."person" = $2 AND p."person" = $2
             AND (NOT p."mixed" OR p."checked" > $3)"#,
    )
    .bind(document)
    .bind(me()?.id)
    .bind(fresh())
    .one::<(i64, String)>()?;
    let (paper, file) = held.ok_or_else(Error::not_found)?;
    if may_see(&file)? {
        Ok(paper)
    } else {
        Err(Error::not_found())
    }
}

pub fn open_ones(ids: &[i64]) -> Result<Vec<i64>> {
    if ids.len() < 2 {
        return Ok(ids.to_vec());
    }
    let held: Vec<(i64, String)> = by_many(ids, |ids| {
        statement(
            r#"SELECT d."id", w."file" FROM "document" d JOIN "place" p ON p."id" = abs(d."place")
               JOIN "paper" w ON w."id" = d."paper"
               WHERE d."person" = $2 AND p."person" = $2 AND (NOT p."mixed" OR p."checked" > $3)
                 AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
               ORDER BY d."id""#,
        )
        .bind(Json(ids))
        .bind(me()?.id)
        .bind(fresh())
        .rows()
    })?;
    let files: Vec<String> = held.iter().map(|(_, file)| file.clone()).collect();
    let open = still(None, &files)?;
    let held = held.into_iter().filter(|(_, file)| open.contains(file));
    Ok(held.map(|(id, _)| id).collect())
}

pub fn text(document: i64, from: i64) -> Result<Text> {
    let paper = paper_of(document)?;
    let mut rows: Vec<(i64, String, String, Option<Json<Sure>>)> = statement(
        r#"SELECT "number", "text", "state", "sure" FROM (
               SELECT "number", "text", "state", "sure",
                      sum(length("text")) OVER (ORDER BY "number") - length("text") AS "before"
               FROM "sheet" WHERE "paper" = $1 AND "number" >= $2) s
           WHERE "before" < $3 ORDER BY "number" LIMIT 101"#,
    )
    .bind(paper)
    .bind(from)
    .bind(SHOWN)
    .rows()?;
    let last = statement(r#"SELECT max("number") FROM "sheet" WHERE "paper" = $1"#)
        .bind(paper)
        .one::<(Option<i64>,)>()?;
    rows.truncate(100);
    let next = rows.last().map_or(from, |(number, ..)| number + 1);
    let is_more = last.is_some_and(|(last,)| last.is_some_and(|last| last >= next));
    Ok(Text {
        more: is_more.then_some(next),
        pages: rows
            .into_iter()
            .map(|(number, text, state, sure)| Page {
                number: number + 1,
                text: match sure {
                    Some(sure) => without_crumbs(&text, &sure.0),
                    None => text,
                },
                scanned: matches!(state.as_str(), "read" | "scan"),
                unread: state == "failed",
            })
            .collect(),
    })
}

fn is_crumb(piece: &str, sure: u8) -> bool {
    let piece = piece.trim();
    let is_sign = !piece.chars().any(char::is_alphanumeric);
    let has_digit = piece.chars().any(|one| one.is_ascii_digit());
    match piece.chars().count() {
        0 | 1 => sure < DOUBT && !has_digit,
        2 | 3 => sure < DOUBT && (is_sign || (sure < DOUBT / 2 && !has_digit)),
        _ => false,
    }
}

fn without_crumbs(text: &str, sure: &Sure) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut from = 0;
    for (end, sure) in sure {
        let end = text.floor_char_boundary(*end as usize);
        let piece = text.get(from..end).unwrap_or_default();
        if is_crumb(piece, *sure) {
            if piece.starts_with('\n') {
                kept.push('\n');
            }
        } else if kept.ends_with('\n') {
            kept.push_str(piece.trim_start());
        } else {
            kept.push_str(piece);
        }
        from = end.max(from);
    }
    kept.push_str(text.get(from..).unwrap_or_default());
    kept
}

#[cfg(test)]
mod tests {
    use super::without_crumbs;

    #[test]
    fn single_signs_read_with_doubt_are_not_shown() {
        let text = "Datum\t18.08.2025\t)\n'y\tRechnung\tA\t7\nEnde";
        let mut at = 0;
        let sure = [96, 95, 40, 30, 90, 95, 50, 60];
        let pieces = text.split_inclusive(['\t', '\n']).zip(sure);
        let sure = pieces.map(|(piece, sure)| {
            at += piece.len();
            let end = if at == text.len() { at } else { at - 1 };
            (u32::try_from(end).unwrap_or_default(), sure)
        });
        let shown = without_crumbs(text, &sure.collect());
        assert_eq!(shown, "Datum\t18.08.2025\nRechnung\tA\t7\nEnde");
    }
}
