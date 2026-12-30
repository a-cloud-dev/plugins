use acloud::Subject;
use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};

use super::owing;
use super::tables::{Circle, Searched};
use super::tally;
use crate::context::shortened;
use crate::work;

const LONGEST_TITLE: usize = 74;
const LONGEST_TEXT: usize = 60_000;
const AT_ONCE: i64 = 200;
const MOST_BYTES: i64 = 300_000;

struct Page {
    entries: Vec<Entry>,
    gone: Vec<String>,
    upto: Option<i64>,
}

type Row = (
    String,
    i64,
    String,
    Option<Json<Blob>>,
    Option<String>,
    bool,
    Timestamp,
    String,
);

const TOLD: &str = r#"SELECT s."event", s."position", s."text", s."file", s."root", s."redacted", s."at",
        coalesce(m."name", '') FROM "said" s
    LEFT JOIN "membership" m ON m."room" = s."room" AND m."person" = s."person"
    WHERE s."room" = $1 AND s."kind" = 'message'
        AND s."event" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))
    ORDER BY s."position""#;

fn after(room: &str, position: i64) -> Result<Vec<Row>> {
    let next: Vec<(String, i64)> = acloud::db::statement(
        r#"SELECT "event", (sum(octet_length("text") + 1000) OVER (ORDER BY "position"))::bigint
            FROM (SELECT "event", "position", "text" FROM "said" WHERE "room" = $1 AND "position" > $2
                AND "kind" = 'message' ORDER BY "position" LIMIT $3) next ORDER BY "position""#,
    )
    .bind(room.to_owned())
    .bind(position)
    .bind(AT_ONCE)
    .rows()?;
    let fits = next.iter().take_while(|(_, sum)| *sum <= MOST_BYTES);
    let most = fits.count().max(1);
    let events: Vec<String> = next
        .into_iter()
        .take(most)
        .map(|(event, _)| event)
        .collect();
    rows(room, &events)
}

fn rows(room: &str, events: &[String]) -> Result<Vec<Row>> {
    if events.is_empty() {
        return Ok(Vec::new());
    }
    acloud::db::statement(TOLD)
        .bind(room.to_owned())
        .bind(Json(events.to_vec()))
        .rows()
}

fn within(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes)]
}

fn entry(gate: &Searched, circles: &[Circle], row: &Row) -> Option<Entry> {
    let (event, position, text, file, root, is_gone, at, name) = row;
    let circle = circles.iter().rfind(|one| one.begins <= *position)?;
    let file = file.as_ref().map_or("", |file| file.0.name.as_str());
    let line = text.lines().map(str::trim).find(|line| !line.is_empty());
    let title = line.unwrap_or(file);
    if *is_gone || !circle.open || title.is_empty() {
        return None;
    }
    let text = [text.as_str(), file].join("\n");
    let thread = root
        .as_ref()
        .map_or_else(String::new, |root| format!("&thread={root}"));
    Some(Entry {
        id: event.clone(),
        about: vec![
            Subject::from(&gate.resource()),
            Subject::from(&circle.resource()),
        ],
        title: shortened(&format!("{name}: {title}"), LONGEST_TITLE),
        text: within(text.trim(), LONGEST_TEXT).to_owned(),
        path: format!(
            "/c/{}?at={}{thread}",
            gate.room,
            root.as_ref().unwrap_or(event)
        ),
        changed_at: *at,
    })
}

fn told(gate: &Searched, rows: &[Row]) -> Result<Page> {
    let circles = Circle::query()
        .filter(Circle::ROOM.eq(gate.room.as_str()))
        .order_by("begins")
        .all()?;
    let (mut entries, mut gone) = (Vec::new(), Vec::new());
    for row in rows {
        match entry(gate, &circles, row).filter(|_| gate.open) {
            Some(entry) => entries.push(entry),
            None => gone.push(row.0.clone()),
        }
    }
    Ok(Page {
        entries,
        gone,
        upto: rows.last().map(|row| row.1),
    })
}

fn save(page: &Page) -> Result<()> {
    if !page.gone.is_empty() {
        search::remove(&page.gone)?;
    }
    if !page.entries.is_empty() {
        search::put(&page.entries)?;
    }
    Ok(())
}

fn gate(room: &str) -> Result<Option<Searched>> {
    Searched::query().filter(Searched::ROOM.eq(room)).first()
}

pub fn take_in(room: &str) -> Result<()> {
    tally::hold(room)?;
    let Some(gate) = gate(room)? else {
        return Ok(());
    };
    if gate.is_exposed() {
        return Ok(());
    }
    let page = told(&gate, &after(room, gate.upto)?)?;
    let Some(upto) = page.upto else {
        return owing::emptied(room);
    };
    save(&page)?;
    Searched { upto, ..gate }.update()?;
    work::FIND.key(room).enqueue(&room.to_owned())
}

pub fn refresh(room: &str, events: &[String]) -> Result<()> {
    let Some(gate) = gate(room)?.filter(|gate| gate.open) else {
        return Ok(());
    };
    let rows = rows(room, events)?;
    let mut page = told(&gate, &rows)?;
    if gate.is_exposed() {
        page.entries.clear();
        wait(&gate, &rows)?;
    }
    save(&page)
}

fn wait(gate: &Searched, rows: &[Row]) -> Result<()> {
    let Some(first) = rows.first().map(|row| row.1) else {
        return Ok(());
    };
    acloud::db::statement(r#"UPDATE "searched" SET "upto" = least("upto", $2) WHERE "id" = $1"#)
        .bind(gate.id)
        .bind(first - 1)
        .execute()
        .map(drop)
}

pub fn everything(from: Option<&str>) -> Result<Batch> {
    let mut parts = from.unwrap_or("0 0").split(' ');
    let mut part = || parts.next().and_then(|one| one.parse().ok()).unwrap_or(0);
    let (at, position): (i64, i64) = (part(), part());
    let next = Searched::query()
        .filter(Searched::ID.ge(Id::from(at)))
        .filter(Searched::OPEN.eq(true))
        .order_by(Searched::ID)
        .first()?;
    let Some(gate) = next else {
        return Ok(Batch::default());
    };
    let position = if gate.id == Id::from(at) { position } else { 0 };
    let mut rows = after(&gate.room, position)?;
    if gate.is_exposed() {
        rows.retain(|row| row.1 <= gate.upto);
    }
    let page = told(&gate, &rows)?;
    let next = page.upto.map_or_else(
        || format!("{} 0", gate.id.get() + 1),
        |upto| format!("{} {upto}", gate.id),
    );
    Ok(Batch {
        entries: page.entries,
        next: Some(next),
    })
}
