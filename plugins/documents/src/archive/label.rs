use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;

use super::setup::{MOST, archive};
use crate::history::{By, acting, noting};
use crate::source::still;

pub fn number_in(text: &str, prefix: &str) -> Option<i64> {
    let digits = text.strip_prefix(prefix)?;
    let is_number = !digits.is_empty() && digits.bytes().all(|one| one.is_ascii_digit());
    let number: i64 = is_number.then(|| digits.parse().ok()).flatten()?;
    (1..=MOST).contains(&number).then_some(number)
}

pub struct Labelled {
    pub file: String,
    pub number: i64,
}

pub fn labels(ids: &[i64], prefix: &str) -> Result<BTreeMap<i64, Labelled>> {
    let rows: Vec<(i64, String, String)> = statement(
        r#"SELECT d."id", w."file", s."codes" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           JOIN "sheet" s ON s."paper" = w."id"
           WHERE s."codes" <> ''
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
           ORDER BY d."id", s."number""#,
    )
    .bind(Json(ids.to_vec()))
    .rows()?;
    let mut found = BTreeMap::new();
    for (id, file, codes) in rows {
        let number = codes.split(' ').find_map(|one| number_in(one, prefix));
        if let Some(number) = number {
            found.entry(id).or_insert(Labelled { file, number });
        }
    }
    Ok(found)
}

pub fn assign(person: &str, ids: &[i64]) -> Result<()> {
    let Some(archive) = archive(person)? else {
        return Ok(());
    };
    let found = labels(ids, &archive.prefix)?;
    let files: Vec<String> = found.values().map(|one| one.file.clone()).collect();
    if files.is_empty() {
        return Ok(());
    }
    let open = still(Some(person), &files)?;
    let mut given = BTreeSet::new();
    let found: Vec<(i64, i64)> = found
        .into_iter()
        .filter(|(_, one)| open.contains(&one.file) && given.insert(one.number))
        .map(|(id, one)| (id, one.number))
        .collect();
    if found.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = found.iter().map(|(id, _)| *id).collect();
    acting(By::Paper, || {
        noting(person, &ids, || number_all(person, found))
    })
}

fn number_all(person: &str, found: Vec<(i64, i64)>) -> Result<()> {
    statement(
        r#"UPDATE "document" SET "archived" = (e.pair->>1)::bigint
           FROM jsonb_array_elements($2) AS e(pair)
           WHERE "document"."id" = (e.pair->>0)::bigint AND "document"."person" = $1
             AND "document"."archived" IS NULL AND NOT "document"."is_numbered"
             AND NOT EXISTS (SELECT 1 FROM "document" o WHERE o."person" = $1
                             AND o."archived" = (e.pair->>1)::bigint)"#,
    )
    .bind(person.to_owned())
    .bind(Json(found))
    .execute()?;
    raise(person)
}

pub fn raise(person: &str) -> Result<()> {
    statement(
        r#"UPDATE "archive" SET "last" = greatest("last", (SELECT coalesce(max(d."archived"), 0)
               FROM "document" d WHERE d."person" = $1)) WHERE "person" = $1"#,
    )
    .bind(person.to_owned())
    .execute()
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::number_in;

    #[test]
    fn only_a_label_with_the_own_letters_is_a_number() {
        assert_eq!(number_in("ASN00012", "ASN"), Some(12));
        assert_eq!(number_in("ASN999999999", "ASN"), Some(999_999_999));
        for text in [
            "ASN0",
            "ADA00012",
            "ASN",
            "ASNX12",
            "12",
            "ASN+12",
            "ASN1000000000",
        ] {
            assert_eq!(number_in(text, "ASN"), None, "{text}");
        }
    }
}
