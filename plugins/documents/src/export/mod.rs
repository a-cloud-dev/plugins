mod part;
mod table;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::time::Duration;

use acloud::blobs::{self, Blob, Upload};
use acloud::db::statement;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;
use acloud::serde_json::from_str;

use crate::pack::{Pack, named};
use crate::search::Search;
use crate::shelf::{self, Hit, Wanted, find_from};
use crate::source::still;
pub use part::{Piece, gather};
use part::{Taken, parts_of};
use table::table;

const MOST: i64 = 2_000;
const MOST_BYTES: i64 = 200 * 1024 * 1024;
const MOST_WORDS: i64 = 8 * 1024 * 1024;
const FOUND_AT_ONCE: i64 = 400;
const KEPT: Duration = Duration::from_secs(3_600);
const AT_ONCE: i64 = 100;

const DROP_PARTS: &str = r#"DELETE FROM "bundle" WHERE "id" IN
           (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e) AND "person" = $2
       RETURNING "blob""#;

#[data]
pub struct Export {
    wanted: String,
    ids: Option<String>,
    files: bool,
    parts: Option<String>,
}

#[data]
pub struct Weight {
    pub count: i64,
    pub bytes: i64,
    pub most: i64,
    pub fits: bool,
    pub wordy: bool,
    pub parts: Vec<Vec<i64>>,
}

fn numbers_in(text: &str) -> impl Iterator<Item = i64> {
    text.split(',').filter_map(|id| id.parse().ok())
}

impl Export {
    fn wanted(&self) -> Result<Wanted> {
        from_str(&self.wanted).map_err(|_| Error::invalid("this list is not known"))
    }

    fn hits(&self) -> Result<Vec<Hit>> {
        let person = me()?.id;
        let wanted = self.wanted()?;
        let search = Search::wanted(&person, &wanted)?;
        let mut hits = Vec::new();
        while (hits.len() as i64) <= MOST {
            let more = find_from(
                &person,
                &wanted,
                &search,
                (hits.len() as i64, FOUND_AT_ONCE),
            )?;
            let is_last = (more.len() as i64) < FOUND_AT_ONCE;
            hits.extend(more);
            if is_last {
                break;
            }
        }
        if let Some(ids) = &self.ids {
            let ids: BTreeSet<i64> = numbers_in(ids).collect();
            hits.retain(|hit| ids.contains(&hit.id));
        }
        let files: Vec<String> = hits.iter().map(|hit| hit.file.clone()).collect();
        let open = still(None, &files)?;
        hits.retain(|hit| open.contains(&hit.file));
        Ok(hits)
    }
}

fn words_of(ids: &[i64]) -> Result<i64> {
    let words = statement(
        r#"SELECT ((SELECT coalesce(sum(octet_length("text")), 0) FROM "note" WHERE "document" IN
                        (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e))
                 + (SELECT coalesce(sum(octet_length("text")), 0) FROM "value" WHERE "document" IN
                        (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)))::bigint"#,
    )
    .bind(Json(ids.to_vec()))
    .one::<(i64,)>()?;
    Ok(words.map_or(0, |(words,)| words))
}

fn weighed(hits: &[Hit], has_files: bool) -> Result<Weight> {
    let papers: Vec<i64> = hits.iter().map(|hit| hit.paper).collect();
    let sizes: Vec<(i64, i64)> = statement(
        r#"SELECT "id", "size" FROM "paper"
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(papers))
    .rows()?;
    let sizes: BTreeMap<i64, i64> = sizes.into_iter().collect();
    let sized = hits.iter().map(|hit| {
        let size = sizes.get(&hit.paper).copied().unwrap_or_default();
        (hit.id, size)
    });
    let sized: Vec<(i64, i64)> = sized.collect();
    let bytes: i64 = sized.iter().map(|(_, size)| size).sum();
    let words = words_of(&sized.iter().map(|(id, _)| *id).collect::<Vec<_>>())?;
    let is_wordy = words > MOST_WORDS;
    let count = i64::try_from(hits.len()).unwrap_or(i64::MAX);
    let fits = (1..=MOST).contains(&count) && !is_wordy && (!has_files || bytes <= MOST_BYTES);
    Ok(Weight {
        count,
        bytes,
        most: if count > MOST { MOST } else { MOST_BYTES },
        fits,
        wordy: is_wordy,
        parts: if fits && has_files {
            parts_of(&sized)
        } else {
            Vec::new()
        },
    })
}

pub fn weigh(export: &Export) -> Result<Weight> {
    weighed(&export.hits()?, export.files)
}

struct Writing(Upload);

impl Write for Writing {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .write(bytes)
            .map_err(|error| io::Error::other(error.to_string()))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn broken(_: io::Error) -> Error {
    Error::new(acloud::ErrorKind::Unavailable, "the file was not made")
}

fn packed(hits: &[Hit], taken: Vec<Taken>, is_german: bool) -> Result<Blob> {
    let table_name = if is_german {
        "Dokumente.csv"
    } else {
        "Documents.csv"
    };
    let upload = blobs::create(&zip_name(is_german), "application/zip")?;
    let mut pack = Pack::new(Writing(upload));
    let mut used = BTreeSet::from([table_name.to_lowercase()]);
    let mut names = BTreeMap::new();
    let known: BTreeMap<i64, &str> = hits.iter().map(|hit| (hit.id, &*hit.name)).collect();
    for part in taken {
        part.each(|document, content, sum| {
            let Some(name) = known.get(&document) else {
                return Ok(());
            };
            let name = named(name, &mut used);
            pack.put_known(&name, content, sum).map_err(broken)?;
            names.insert(document, name);
            Ok(())
        })?;
    }
    let text = table(hits, &names, is_german)?;
    pack.put(table_name, &mut text.as_bytes()).map_err(broken)?;
    pack.finish().map_err(broken)?.0.finish()
}

fn zip_name(is_german: bool) -> String {
    let front = if is_german { "Dokumente" } else { "Documents" };
    let now = Timestamp::now().to_string();
    format!("{front} {}.zip", now.get(..10).unwrap_or_default())
}

pub fn give(export: &Export) -> Result<Answer> {
    let me = me()?;
    let hits = export.hits()?;
    let weight = weighed(&hits, export.files)?;
    let parts: Option<Vec<i64>> = export.parts.as_deref().map(|ids| numbers_in(ids).collect());
    if !weight.fits || (parts.is_none() && weight.parts.len() > 1) {
        return Err(Error::invalid("this is too much at once"));
    }
    let done = parts.clone().unwrap_or_default();
    let is_german = me
        .language
        .as_deref()
        .is_some_and(|one| one.starts_with("de"));
    let blob = if export.files {
        let taken = match parts {
            Some(parts) => part::held(&me.id, &parts)?,
            None => vec![Taken::Files(hits.clone())],
        };
        packed(&hits, taken, is_german)?
    } else {
        let text = table(&hits, &BTreeMap::new(), is_german)?;
        let name = zip_name(is_german).replace(".zip", ".csv");
        blobs::store(&name, "text/csv", text.as_bytes())?
    };
    blob.keep()?;
    drop_some(
        &statement(DROP_PARTS)
            .bind(Json(done))
            .bind(me.id.clone())
            .rows()?,
    );
    part::note(&me.id, &blob, Vec::new())?;
    Ok(shelf::screen(export.wanted()?)?.file("export", &blob, Presentation::Download))
}

pub fn tidy() -> Result<()> {
    let old: Vec<(String,)> = statement(
        r#"DELETE FROM "bundle" WHERE "id" IN
               (SELECT "id" FROM "bundle" WHERE "made" < $1 ORDER BY "id" LIMIT $2)
           RETURNING "blob""#,
    )
    .bind(Timestamp::now().minus(KEPT))
    .bind(AT_ONCE)
    .rows()?;
    drop_some(&old);
    Ok(())
}

pub fn drop_of(person: &str) -> Result<()> {
    let old: Vec<(String,)> =
        statement(r#"DELETE FROM "bundle" WHERE "person" = $1 RETURNING "blob""#)
            .bind(person.to_owned())
            .rows()?;
    drop_some(&old);
    Ok(())
}

fn drop_some(blobs: &[(String,)]) {
    for (blob,) in blobs {
        crate::queue::release(blob);
    }
}
