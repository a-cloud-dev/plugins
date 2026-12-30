use acloud::db::statement;
use acloud::pages::{Answer, Presentation, redirect};
use acloud::prelude::*;

use crate::roaming::Frame;
use crate::sources::Lost;
use crate::{albums, marks, open};

const FIRST: i64 = 60;
const MOST_CELLS: i64 = 400;
const MOST_WHOLE: usize = 100;
const MOST_VIEWS: i64 = 20;
const LONGEST_VIEW: usize = 32;
const NEW_VIEW: usize = 12;

#[data]
pub struct Seen {
    pub w: Option<String>,
}

impl Seen {
    pub fn view(&self) -> &str {
        let view = self.w.as_deref().unwrap_or_default();
        let is_plain = view.bytes().all(|byte| byte.is_ascii_alphanumeric());
        if is_plain && view.len() <= LONGEST_VIEW {
            view
        } else {
            ""
        }
    }

    pub fn on(
        &self,
        address: String,
        screen: impl FnOnce(&str) -> Result<Answer>,
    ) -> Result<Answer> {
        match self.view() {
            "" => {
                let mut view = Uuid::random().to_string().replace('-', "");
                view.truncate(NEW_VIEW);
                let begun = Self { w: Some(view) };
                Ok(redirect(begun.added_to(address)))
            }
            view => screen(view),
        }
    }

    pub fn added_to(&self, address: String) -> String {
        match (self.view(), address.contains('?')) {
            ("", _) => address,
            (view, true) => format!("{address}&w={view}"),
            (view, false) => format!("{address}?w={view}"),
        }
    }
}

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

pub fn kept(view: &str, album: Option<i64>) -> Result<InSight> {
    let kept: Option<Row> =
        statement(r#"SELECT "start", "most", "whole", "album" FROM "sight" WHERE "person" = $1 AND "view" = $2"#)
            .bind(me()?.id)
            .bind(view.to_owned())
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

pub fn look(view: &str, sight: &InSight) -> Result<()> {
    if sight.whole.len() > MOST_WHOLE {
        return Err(Error::invalid("choose 100 pictures at most"));
    }
    statement(
        r#"INSERT INTO "sight" ("person", "start", "most", "whole", "album", "view", "touched")
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           ON CONFLICT ("person", "view") DO UPDATE SET "start" = excluded."start",
           "most" = excluded."most", "whole" = excluded."whole", "album" = excluded."album", "touched" = excluded."touched""#,
    )
    .bind(me()?.id)
    .bind(sight.start.max(0))
    .bind(sight.most.clamp(1, MOST_CELLS))
    .bind(Json(sight.whole.clone()))
    .bind(sight.album)
    .bind(view.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    forget_old()
}

pub fn frame(view: &str) -> Result<Option<Frame>> {
    let kept: Option<(Option<Json<Frame>>,)> =
        statement(r#"SELECT "frame" FROM "sight" WHERE "person" = $1 AND "view" = $2"#)
            .bind(me()?.id)
            .bind(view.to_owned())
            .one()?;
    Ok(kept.and_then(|(frame,)| frame).map(|frame| frame.0))
}

pub fn roam(view: &str, frame: Frame) -> Result<()> {
    statement(
        r#"INSERT INTO "sight" ("person", "start", "most", "whole", "view", "touched", "frame")
           VALUES ($1, 0, $2, $3, $4, $5, $6)
           ON CONFLICT ("person", "view") DO UPDATE SET "frame" = excluded."frame", "touched" = excluded."touched""#,
    )
    .bind(me()?.id)
    .bind(FIRST)
    .bind(Json(Vec::<i64>::new()))
    .bind(view.to_owned())
    .bind(Timestamp::now())
    .bind(Json(frame))
    .execute()?;
    forget_old()
}

fn forget_old() -> Result<()> {
    statement(
        r#"DELETE FROM "sight" WHERE "person" = $1 AND "id" NOT IN (
               SELECT "id" FROM "sight" WHERE "person" = $1
               ORDER BY "touched" DESC, "id" DESC LIMIT $2)"#,
    )
    .bind(me()?.id)
    .bind(MOST_VIEWS)
    .execute()?;
    Ok(())
}

pub fn files_of(ids: &[i64], lost: &Lost) -> Result<Vec<(i64, String)>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Id, String)> = statement(
        r#"SELECT "id", "file" FROM "photo" WHERE "person" = $1
           AND (jsonb_array_length($2 -> 'sources') = 0 OR EXISTS (
               SELECT 1 FROM "within" WHERE "within"."photo" = "photo"."id"
               AND "within"."source" NOT IN (
                   SELECT cast(jsonb_array_elements_text($2 -> 'sources') AS bigint))))
           AND "gone" IS NULL AND "id" NOT IN (SELECT cast(jsonb_array_elements_text($2 -> 'photos') AS bigint))
           AND "id" IN (SELECT cast(jsonb_array_elements_text($3) AS bigint))"#,
    )
    .bind(me()?.id)
    .bind(Json(lost.clone()))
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
    let open = open::of(&found)?;
    found.retain(|(id, _)| open.contains(id));
    found.extend(albums::reachable(&others)?);
    Ok(found)
}

pub fn named(ids: &[i64], lost: &Lost) -> Result<Vec<Named>> {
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
