use std::io::{BufReader, Read};
use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use super::sheet;
use crate::books::Books;
use crate::budget::Budget;
use crate::change;
use crate::language::refuse;
use crate::list::{self, ListQuery};
use crate::tables::{Export, NewExport, Part};
use crate::vcard::{self, Fields, as_version};

const READ_AT_ONCE: usize = 20;
const WORK_FOR: Duration = Duration::from_secs(6);
const CARDS_A_STEP: usize = 1_000;
const PER_STEP: usize = 1000;
const MOST_HELD: usize = 200_000;

#[acloud::data]
#[derive(Clone, Default)]
pub struct Wanted {
    #[serde(default)]
    pub ids: Vec<Id>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub format: String,
}

#[acloud::data]
pub struct State {
    pub id: Id,
    pub format: String,
    pub place: i64,
    pub total: usize,
    pub count: i64,
    pub done: bool,
}

struct Writer {
    upload: blobs::Upload,
    held: Vec<u8>,
}

impl Writer {
    fn new(name: &str, media: &str) -> Result<Self> {
        Ok(Self {
            upload: blobs::create(name, media)?,
            held: Vec::new(),
        })
    }

    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.held.extend_from_slice(bytes);
        if self.held.len() >= MOST_HELD {
            self.upload.write(&self.held)?;
            self.held.clear();
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Blob> {
        if !self.held.is_empty() {
            self.upload.write(&self.held)?;
        }
        let file = self.upload.finish()?;
        file.keep()?;
        Ok(file)
    }
}

fn chosen(books: &Books, wanted: &Wanted) -> Result<Vec<Id>> {
    if !wanted.ids.is_empty() {
        return Ok(crate::person::same_people(&wanted.ids));
    }
    list::every_id(
        books,
        &ListQuery {
            label: wanted.label.clone(),
            book: wanted.book.clone(),
            view: list::EVERYONE.to_owned(),
            ..ListQuery::default()
        },
    )
}

pub fn begin(books: &Books, wanted: &Wanted) -> Result<Id> {
    forget_old()?;
    let cards = chosen(books, wanted)?;
    if cards.is_empty() {
        return Err(refuse(
            "There is nothing to export",
            "Es gibt nichts zu exportieren",
        ));
    }
    let made = Export::insert(NewExport {
        person: me()?.id,
        format: match wanted.format.as_str() {
            known @ ("vcard4" | "google" | "outlook") => known.to_owned(),
            _ => "vcard".to_owned(),
        },
        cards: Json(cards),
        place: 0,
        count: 0,
        parts: Json(Vec::new()),
        blob: String::new(),
        made_at: Timestamp::now(),
    })?;
    let id = made.id;
    advance(books, made)?;
    Ok(id)
}

fn own(id: Id) -> Result<Export> {
    let found = Export::get(id)?;
    if found.person == me()?.id {
        Ok(found)
    } else {
        Err(Error::not_found())
    }
}

pub fn state(id: Id) -> Result<(State, Option<Blob>)> {
    let found = own(id)?;
    let done = !found.blob.is_empty();
    let state = State {
        id,
        format: found.format,
        place: found.place,
        total: found.cards.0.len(),
        count: found.count,
        done,
    };
    let file = if done {
        Some(blobs::get(&found.blob)?)
    } else {
        None
    };
    Ok((state, file))
}

pub fn proceed(books: &Books, id: Id) -> Result<()> {
    let found = own(id)?;
    if found.blob.is_empty() {
        advance(books, found)?;
    }
    Ok(())
}

fn advance(books: &Books, mut state: Export) -> Result<()> {
    let start = usize::try_from(state.place)?;
    let total = state.cards.0.len();
    if start < total {
        let end = total.min(start + PER_STEP);
        let (part, count, taken) = portion(books, &state.format, &state.cards.0[start..end])?;
        state.parts.0.push(part);
        state.place = i64::try_from(start + taken)?;
        state.count += count;
    }
    if start == total || start == 0 && state.place == i64::try_from(total)? {
        state.blob = joined(&state)?.id;
        for part in std::mem::take(&mut state.parts.0) {
            blobs::release(&part.blob)?;
        }
    }
    state.update()?;
    Ok(())
}

fn version(format: &str) -> Option<&'static str> {
    match format {
        "vcard" => Some("3.0"),
        "vcard4" => Some("4.0"),
        _ => None,
    }
}

fn portion(books: &Books, format: &str, cards: &[Id]) -> Result<(Part, i64, usize)> {
    let mut writer = Writer::new("part", "application/octet-stream")?;
    let mut all: Vec<Fields> = Vec::new();
    let (mut count, mut taken) = (0, 0);
    let mut budget = Budget::new(WORK_FOR, CARDS_A_STEP);
    for some in cards.chunks(READ_AT_ONCE) {
        if budget.is_spent() {
            break;
        }
        taken += some.len();
        for held in change::held(books, some)? {
            let Ok(node) = held.node() else {
                continue;
            };
            count += 1;
            if let Some(version) = version(format) {
                let text = change::whole(&as_version(&node, version), held.photo)?;
                budget.spend(0, text.len());
                writer.write(text.as_bytes())?;
            } else {
                all.push(vcard::fields(&node));
            }
        }
    }
    let (text, widths) = match format {
        "google" => sheet::google(&all),
        "outlook" => (sheet::outlook(&all), Vec::new()),
        _ => (String::new(), Vec::new()),
    };
    writer.write(text.as_bytes())?;
    let blob = writer.finish()?.id;
    Ok((Part { blob, widths }, count, taken))
}

fn joined(state: &Export) -> Result<Blob> {
    let is_cards = version(&state.format).is_some();
    let mut writer = if is_cards {
        Writer::new("contacts.vcf", "text/vcard")?
    } else {
        Writer::new("contacts.csv", "text/csv")?
    };
    let widths = sheet::widest(state.parts.0.iter().map(|part| part.widths.as_slice()));
    match state.format.as_str() {
        "google" => writer.write(sheet::google_head(&widths).as_bytes())?,
        "outlook" => writer.write(sheet::outlook_head().as_bytes())?,
        _ => {}
    }
    for part in &state.parts.0 {
        let blob = blobs::get(&part.blob)?;
        let mut reader = BufReader::new(blob.reader());
        if part.widths == widths {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes).map_err(unreadable)?;
            writer.write(&bytes)?;
        } else {
            sheet::padded(reader, &part.widths, &widths, |line| writer.write(line))?;
        }
    }
    writer.finish()
}

fn unreadable(_: std::io::Error) -> Error {
    Error::invalid("the export is gone, start it again")
}

pub fn forget_old() -> Result<()> {
    let gone: Vec<(String, Json<Vec<Part>>)> = statement(
        "DELETE FROM export WHERE made_at < now() - interval '2 hours' RETURNING blob, parts",
    )
    .rows()?;
    for (blob, parts) in gone {
        let parts = parts.0.into_iter().map(|part| part.blob);
        let mut all = parts.chain([blob]).filter(|blob| !blob.is_empty());
        all.try_for_each(|blob| blobs::release(&blob))?;
    }
    Ok(())
}
