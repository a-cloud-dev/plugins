use std::collections::{HashMap, HashSet};

use acloud::ErrorKind;
use acloud::Timestamp;
use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;

use crate::archive::{Archive, Checksum};
use crate::calendars;
use crate::ical::Merged;
use crate::provider::{self, Calendar, Role};
use crate::tables::{Export, NewExport};
use crate::work::jobs;

const KEPT_SECONDS: i64 = 86_400;
const LONGEST_SECONDS: i64 = 3_600;
const HELD: u32 = 512 * 1024;
const STEP_BYTES: usize = 2 * 1024 * 1024;
const STEP_ENTRIES: usize = 2_500;
const KIND: &str = "text/calendar";

#[acloud::data]
pub struct Asked {
    pub calendar: Option<String>,
}

#[acloud::data]
pub struct Progress {
    pub id: Id,
    pub share: f64,
}

#[acloud::data]
#[derive(Clone)]
pub struct State {
    is_packed: bool,
    entries: u32,
    sheets: Vec<Sheet>,
}

#[acloud::data]
#[derive(Clone)]
struct Sheet {
    calendar: String,
    title: String,
    name: String,
    zones: HashSet<String>,
    after: Option<Id>,
    read: u32,
    pieces: Vec<String>,
    size: u64,
    checksum: Checksum,
    is_whole: bool,
}

struct Room {
    bytes: usize,
    entries: usize,
}

impl Room {
    const fn is_left(&self) -> bool {
        self.bytes < STEP_BYTES && self.entries < STEP_ENTRIES
    }
}

impl Sheet {
    fn of(calendar: Calendar, name: String) -> Self {
        Self {
            calendar: calendar.id,
            title: calendar.details.name,
            name,
            zones: HashSet::new(),
            after: None,
            read: 0,
            pieces: Vec::new(),
            size: 0,
            checksum: Checksum::default(),
            is_whole: false,
        }
    }

    fn write_on(&mut self, room: &mut Room, is_packed: bool) -> Result<()> {
        let mut piece = blobs::create(&self.name, KIND)?;
        let mut merged = Merged::with(std::mem::take(&mut self.zones));
        let mut text = String::new();
        if self.pieces.is_empty() {
            text = Merged::head(&self.title);
        }
        while !self.is_whole && room.is_left() {
            let part = provider::following(&self.calendar, self.after)?;
            for object in &part.objects {
                text.push_str(&merged.add(&object.data));
            }
            room.entries += part.count;
            self.read += u32::try_from(part.count).unwrap_or(u32::MAX);
            self.is_whole = part.last.is_none();
            self.after = part.last;
            if self.is_whole {
                text.push_str(Merged::foot());
            }
            if is_packed {
                self.checksum.add(text.as_bytes());
            }
            room.bytes += text.len();
            self.size += text.len() as u64;
            piece.write(text.as_bytes())?;
            text.clear();
        }
        self.zones = merged.into_zones();
        let piece = piece.finish()?;
        piece.keep()?;
        self.pieces.push(piece.id);
        Ok(())
    }

    fn copy(&self, to: &mut Upload) -> Result<()> {
        for piece in &self.pieces {
            let piece = blobs::get(piece)?;
            let mut at = 0;
            while at < piece.size {
                let bytes = piece.read(at, HELD)?;
                at += bytes.len() as u64;
                to.write(&bytes)?;
            }
        }
        Ok(())
    }
}

impl State {
    fn write_on(&mut self) -> Result<()> {
        let mut room = Room {
            bytes: 0,
            entries: 0,
        };
        let is_packed = self.is_packed;
        for sheet in self.sheets.iter_mut().filter(|sheet| !sheet.is_whole) {
            if !room.is_left() {
                break;
            }
            sheet.write_on(&mut room, is_packed)?;
        }
        Ok(())
    }

    fn share(&self) -> f64 {
        if self.sheets.iter().all(|sheet| sheet.is_whole) {
            return 1.0;
        }
        let read: u32 = self.sheets.iter().map(|sheet| sheet.read).sum();
        (f64::from(read) / f64::from(self.entries.max(1))).min(0.99)
    }

    fn packed(&self) -> Result<Blob> {
        let mut upload = blobs::create("calendars.zip", "application/zip")?;
        let mut archive = Archive::default();
        for sheet in &self.sheets {
            upload.write(&archive.entry(&sheet.name, sheet.checksum.sum(), sheet.size)?)?;
            sheet.copy(&mut upload)?;
        }
        upload.write(&archive.close()?)?;
        upload.finish()
    }

    fn joined(&self) -> Result<Blob> {
        let sheet = self.sheets.first().ok_or_else(Error::not_found)?;
        if let [piece] = sheet.pieces.as_slice() {
            return blobs::get(piece);
        }
        let mut upload = blobs::create(&sheet.name, KIND)?;
        sheet.copy(&mut upload)?;
        upload.finish()
    }
}

fn file_name(calendar: &Calendar) -> String {
    format!("{}.ics", calendar.details.name.replace(['/', '\\'], "-"))
}

fn told_apart(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    names
        .map(|name| {
            let count = seen.entry(name.to_lowercase()).or_default();
            *count += 1;
            match (*count, name.strip_suffix(".ics")) {
                (2.., Some(stem)) => format!("{stem} ({count}).ics"),
                _ => name,
            }
        })
        .collect()
}

fn chosen(asked: &Asked) -> Result<Vec<Calendar>> {
    let Some(id) = &asked.calendar else {
        let mut own = provider::everything()?;
        own.retain(|found| found.role == Role::Owner);
        return Ok(own);
    };
    let found = calendars::one(id)?;
    if found.role == Role::Busy {
        return Err(Error::denied());
    }
    Ok(vec![found])
}

fn released(piece: &str) -> Result<()> {
    match blobs::release(piece) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

fn drop_pieces(export: &Export, but: Option<&str>) -> Result<()> {
    let sheets = export.state.0.sheets.iter();
    for piece in sheets.flat_map(|sheet| &sheet.pieces) {
        if but != Some(piece) {
            released(piece)?;
        }
    }
    acloud::db::statement(r#"DELETE FROM "export" WHERE "id" = $1"#)
        .bind(export.id)
        .execute()
        .map(drop)
}

pub fn forget_old() -> Result<()> {
    let old = Timestamp::now().unix_seconds() - LONGEST_SECONDS;
    for export in Export::query().filter(Export::AT.lt(old)).all()? {
        drop_pieces(&export, None)?;
    }
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    for export in Export::query()
        .filter(Export::PERSON.eq(person.to_owned()))
        .all()?
    {
        drop_pieces(&export, None)?;
    }
    Ok(())
}

fn begun(id: Id) -> Result<Export> {
    let old = Timestamp::now().unix_seconds() - LONGEST_SECONDS;
    Export::query()
        .filter(Export::ID.eq(id))
        .filter(Export::PERSON.eq(me()?.id))
        .filter(Export::AT.ge(old))
        .first()?
        .ok_or_else(Error::not_found)
}

pub fn begin(asked: &Asked) -> Result<Progress> {
    forget_old()?;
    let all = chosen(asked)?;
    let names = told_apart(all.iter().map(file_name));
    let mut state = State {
        is_packed: asked.calendar.is_none(),
        entries: all
            .iter()
            .map(|found| provider::count(&found.id))
            .sum::<Result<u32>>()?,
        sheets: all
            .into_iter()
            .zip(names)
            .map(|(calendar, name)| Sheet::of(calendar, name))
            .collect(),
    };
    state.write_on()?;
    let share = state.share();
    let made = Export::insert(NewExport {
        person: me()?.id,
        at: Timestamp::now().unix_seconds(),
        state: Json(state),
    })?;
    Ok(Progress { id: made.id, share })
}

fn wait_for_other_steps(id: Id) -> Result<()> {
    acloud::db::statement(r#"SELECT 1 FROM "export" WHERE "id" = $1 FOR UPDATE"#)
        .bind(id)
        .execute()
        .map(drop)
}

pub fn go_on(id: Id) -> Result<Progress> {
    wait_for_other_steps(id)?;
    let mut export = begun(id)?;
    export.state.0.write_on()?;
    let share = export.state.0.share();
    acloud::db::statement(r#"UPDATE "export" SET "state" = $2 WHERE "id" = $1"#)
        .bind(id)
        .bind(export.state)
        .execute()?;
    Ok(Progress { id, share })
}

pub fn file(id: Id) -> Result<Blob> {
    let export = begun(id)?;
    let state = &export.state.0;
    if state.sheets.iter().any(|sheet| !sheet.is_whole) {
        return Err(Error::conflict("the file is not whole yet"));
    }
    let made = if state.is_packed {
        state.packed()?
    } else {
        state.joined()?
    };
    made.keep()?;
    drop_pieces(&export, Some(&made.id))?;
    let gone = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)?;
    Ok(made)
}
