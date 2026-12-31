mod table;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::time::Duration;

use acloud::blobs::{self, Blob, Upload};
use acloud::db::statement;
use acloud::files;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;
use acloud::serde_json::from_str;

use crate::pack::{Pack, named};
use crate::search::Search;
use crate::shelf::{self, Hit, Wanted, find_from};
use crate::source::{is_missing, still};
use table::table;

const MOST: i64 = 2_000;
const MOST_BYTES: i64 = 200 * 1024 * 1024;
const KEPT: Duration = Duration::from_secs(3_600);
const AT_ONCE: i64 = 100;

#[data]
pub struct Export {
    wanted: String,
    ids: Option<String>,
    files: bool,
}

#[data]
pub struct Weight {
    pub count: i64,
    pub bytes: i64,
    pub most: i64,
    pub fits: bool,
}

impl Export {
    fn wanted(&self) -> Result<Wanted> {
        from_str(&self.wanted).map_err(|_| Error::invalid("this list is not known"))
    }

    fn hits(&self) -> Result<Vec<Hit>> {
        let person = me()?.id;
        let wanted = self.wanted()?;
        let search = Search::wanted(&person, &wanted)?;
        let mut hits = find_from(&person, &wanted, &search, (0, MOST + 1))?;
        if let Some(ids) = &self.ids {
            let ids: BTreeSet<i64> = ids.split(',').filter_map(|id| id.parse().ok()).collect();
            hits.retain(|hit| ids.contains(&hit.id));
        }
        let files: Vec<String> = hits.iter().map(|hit| hit.file.clone()).collect();
        let open = still(None, &files)?;
        hits.retain(|hit| open.contains(&hit.file));
        Ok(hits)
    }
}

fn weighed(hits: &[Hit], has_files: bool) -> Result<Weight> {
    let papers: Vec<i64> = hits.iter().map(|hit| hit.paper).collect();
    let bytes = statement(
        r#"SELECT coalesce(sum("size"), 0)::bigint FROM "paper"
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(papers))
    .one::<(i64,)>()?;
    let bytes = bytes.map_or(0, |(bytes,)| bytes);
    let count = i64::try_from(hits.len()).unwrap_or(i64::MAX);
    Ok(Weight {
        count,
        bytes,
        most: if count > MOST { MOST } else { MOST_BYTES },
        fits: (1..=MOST).contains(&count) && (!has_files || bytes <= MOST_BYTES),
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

fn packed(hits: &[Hit], is_german: bool) -> Result<Blob> {
    let table_name = if is_german {
        "Dokumente.csv"
    } else {
        "Documents.csv"
    };
    let upload = blobs::create(&zip_name(is_german), "application/zip")?;
    let mut pack = Pack::new(Writing(upload));
    let mut taken = BTreeSet::from([table_name.to_lowercase()]);
    let mut names = BTreeMap::new();
    let mut room = u64::try_from(MOST_BYTES).unwrap_or_default();
    for hit in hits {
        let blob = match files::open(&hit.file) {
            Ok(blob) if blob.size <= room => blob,
            Err(error) if !is_missing(&error) => return Err(error),
            _ => continue,
        };
        room -= blob.size;
        let name = named(&hit.name, &mut taken);
        pack.put(&name, &mut blob.reader()).map_err(broken)?;
        names.insert(hit.id, name);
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
    if !weighed(&hits, export.files)?.fits {
        return Err(Error::invalid("this is too much at once"));
    }
    let is_german = me
        .language
        .as_deref()
        .is_some_and(|one| one.starts_with("de"));
    let blob = if export.files {
        packed(&hits, is_german)?
    } else {
        let text = table(&hits, &BTreeMap::new(), is_german)?;
        let name = zip_name(is_german).replace(".zip", ".csv");
        blobs::store(&name, "text/csv", text.as_bytes())?
    };
    blob.keep()?;
    statement(r#"INSERT INTO "bundle" ("blob", "made") VALUES ($1, $2)"#)
        .bind(blob.id.clone())
        .bind(Timestamp::now())
        .execute()?;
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
    for (blob,) in old {
        crate::queue::release(&blob);
    }
    Ok(())
}
