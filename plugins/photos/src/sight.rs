use acloud::db::statement;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::{albums, marks};

const FIRST: i64 = 60;
const MOST_CELLS: i64 = 400;
const MOST_WHOLE: usize = 100;

#[data]
pub struct Named {
    pub id: i64,
    pub name: String,
}

pub struct InSight {
    pub start: i64,
    pub most: i64,
    pub whole: Vec<i64>,
    pub album: Option<i64>,
}

type Row = (i64, i64, Json<Vec<i64>>, Option<i64>);

pub fn kept(album: Option<i64>) -> Result<InSight> {
    let kept: Option<Row> =
        statement(r#"SELECT "start", "most", "whole", "album" FROM "sight" WHERE "person" = $1"#)
            .bind(me()?.id)
            .one()?;
    let (start, most, whole) = kept
        .filter(|kept| kept.3 == album)
        .map_or((0, FIRST, Vec::new()), |(start, most, whole, _)| {
            (start, most, whole.0)
        });
    Ok(InSight {
        start,
        most,
        whole,
        album,
    })
}

pub fn look(sight: &InSight) -> Result<()> {
    if sight.whole.len() > MOST_WHOLE {
        return Err(Error::invalid("choose 100 pictures at most"));
    }
    statement(
        r#"INSERT INTO "sight" ("person", "start", "most", "whole", "album")
           VALUES ($1, $2, $3, $4, $5)
           ON CONFLICT ("person") DO UPDATE SET "start" = excluded."start",
           "most" = excluded."most", "whole" = excluded."whole", "album" = excluded."album""#,
    )
    .bind(me()?.id)
    .bind(sight.start.max(0))
    .bind(sight.most.clamp(1, MOST_CELLS))
    .bind(Json(sight.whole.clone()))
    .bind(sight.album)
    .execute()?;
    Ok(())
}

pub fn files_of(ids: &[i64], lost: &[i64]) -> Result<Vec<(i64, String)>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Id, String)> = statement(
        r#"SELECT "id", "file" FROM "photo" WHERE "person" = $1
           AND (jsonb_array_length($2) = 0 OR EXISTS (
               SELECT 1 FROM "within" WHERE "within"."photo" = "photo"."id"
               AND "within"."source" NOT IN (
                   SELECT cast(jsonb_array_elements_text($2) AS bigint))))
           AND "id" IN (SELECT cast(jsonb_array_elements_text($3) AS bigint))"#,
    )
    .bind(me()?.id)
    .bind(Json(lost.to_vec()))
    .bind(Json(ids.to_vec()))
    .rows()?;
    let mut found: Vec<(i64, String)> = rows
        .into_iter()
        .map(|(id, file)| (id.get(), file))
        .collect();
    let others: Vec<i64> = ids
        .iter()
        .copied()
        .filter(|id| found.iter().all(|(known, _)| known != id))
        .collect();
    found.extend(albums::reachable(&others)?);
    Ok(found)
}

pub fn named(ids: &[i64], lost: &[i64]) -> Result<Vec<Named>> {
    if ids.len() > MOST_WHOLE {
        return Err(Error::invalid("choose 100 pictures at most"));
    }
    let mut found = Vec::new();
    for (id, _) in files_of(ids, lost)? {
        let photo = marks::seen(id)?;
        found.push(Named {
            id,
            name: photo.name,
        });
    }
    Ok(found)
}

pub fn with_whole(answer: Answer, files: &[(i64, String)]) -> Answer {
    files.iter().fold(answer, |answer, (id, file)| {
        answer.drive_file(&format!("whole.{id}"), file, Presentation::Inline)
    })
}
