use acloud::blobs::{self, Blob};
use acloud::http::Json;
use acloud::prelude::*;
use acloud::{Timestamp, db, live, me};

use super::import::{self, ImportPart, Piece, Standing};
use super::known::Sight;
use super::missed;
use super::people::People;
pub use super::remarks::ImportView;
use super::remarks::{Remarks, gather, shortened};
use crate::access::{self, Level};
use crate::tables::{ImportRun, NewImportRun, Project};
use crate::work::jobs;
use crate::{dates, fail, secrecy, signals};

const RUNNING: &str = "running";
const STOPPED: &str = "stopped";
const FAILED: &str = "failed";
const DONE: &str = "done";
const SEEN: &str = "seen";
const MOST_TRIES: u32 = 3;
const QUICK_SECONDS: i64 = 5;
const KEPT_SECONDS: i64 = 7 * dates::DAY;
const LOCK: &str = r#"SELECT "id" FROM "import_run" WHERE "id" = $1 FOR UPDATE"#;

#[acloud::data]
pub struct ImportStep {
    pub run: i64,
    pub from: usize,
}

#[acloud::data]
pub struct ImportFile {
    pub run: i64,
    pub file: String,
}

fn mine(project: i64) -> Result<Vec<ImportRun>> {
    ImportRun::query()
        .filter(ImportRun::PROJECT_ID.eq(project))
        .filter(ImportRun::USER_ID.eq(access::person()))
        .filter(ImportRun::STATE.ne(SEEN.to_owned()))
        .order_by_desc("id")
        .all()
}

pub fn shown(project: i64, role: i32) -> Result<Option<ImportView>> {
    if role < Level::Member as i32 {
        return Ok(None);
    }
    Ok(mine(project)?.into_iter().next().map(Into::into))
}

pub fn begin(project: i64, file: Option<Blob>, part: &ImportPart) -> Result<ImportView> {
    let (_, level) = access::project(project, Level::Member)?;
    let file = import::chosen(file)?;
    let sheet = import::read(project, &import::text_of(&file)?, part)?;
    let before = mine(project)?;
    if before.iter().any(|run| run.state == RUNNING) {
        return Err(fail::conflict(
            "An import is running here. Wait until it is done, or stop it.",
            "Hier läuft gerade ein Import. Warte, bis er fertig ist, oder halte ihn an.",
        ));
    }
    let standing = Standing::mine(project, level)?;
    let people = People::new(project, &sheet).chosen(&part.people)?;
    import::prepare(project, &sheet, part)?;
    let people = people.everybody(&sheet, &import::fields(project)?)?;
    for mut run in before {
        run.state = SEEN.to_owned();
        run.update()?;
    }
    file.keep()?;
    let part = ImportPart {
        from: 0,
        first: 0,
        statuses: false,
        people,
        ..part.clone()
    };
    let run = ImportRun::insert(NewImportRun {
        project_id: project,
        user_id: access::person(),
        name: file.name.clone(),
        file_id: file.id.clone(),
        part: Json(part),
        language: me()?.language.unwrap_or_default(),
        is_trusted: standing.is_trusted,
        open: Json(standing.sight.open),
        state: RUNNING.to_owned(),
        reason: String::new(),
        total: sheet.rows.len() as i64,
        created: 0,
        known: 0,
        failed: Json(Vec::new()),
        notes: Json(Remarks::default()),
        created_at: dates::now(),
    })?;
    let id = run.id.get();
    jobs::DROP_IMPORT
        .at(Timestamp::from_unix_seconds(dates::now() + KEPT_SECONDS))
        .enqueue(&ImportFile {
            run: id,
            file: file.id,
        })?;
    jobs::CARRY_IMPORT.enqueue(&ImportStep { run: id, from: 0 })?;
    Ok(run.into())
}

fn standing(run: &ImportRun) -> Result<Standing> {
    let level = access::level_of(run.project_id, &run.user_id)?;
    let Some(level) = level.filter(|level| *level >= Level::Member) else {
        return Err(fail::denied(
            "You may no longer change issues in this project.",
            "Du darfst in diesem Projekt keine Vorgänge mehr ändern.",
        ));
    };
    let mut open = secrecy::open(&[(run.project_id, level)], &[run.project_id])?;
    open.retain(|level| run.open.0.contains(level));
    Ok(Standing {
        is_trusted: run.is_trusted && level >= Level::Admin,
        are_people_told: true,
        sight: Sight {
            me: run.user_id.clone(),
            open,
        },
    })
}

fn brought(run: &ImportRun) -> Result<Piece> {
    let project = Project::find(Id::from(run.project_id))?.ok_or_else(fail::not_found)?;
    let standing = standing(run)?;
    let part = &run.part.0;
    let text = import::text_of(&blobs::get(&run.file_id)?)?;
    let sheet = import::read(run.project_id, &text, part)?;
    import::piece(&project, sheet, part, &standing)
}

fn count(run: &mut ImportRun, found: Piece) {
    let Piece {
        result: found,
        missed,
    } = found;
    run.created += found.created as i64;
    run.known += found.known as i64;
    gather(&mut run.failed.0, found.failed);
    gather(&mut run.notes.0.told, found.notes);
    for lacking in missed {
        missed::add(&mut run.notes.0.missed, lacking);
    }
    match found.next {
        Some(next) => {
            run.part.0.from = next.from;
            run.part.0.first = next.first;
        }
        None => {
            run.part.0.from = run.total as usize;
            run.state = DONE.to_owned();
            shortened(&mut run.failed.0);
            shortened(&mut run.notes.0.told);
        }
    }
}

fn carried(run: &mut ImportRun) -> Result<()> {
    if acloud::jobs::attempt() > MOST_TRIES {
        run.state = FAILED.to_owned();
        run.reason = fail::pick(
            "The import could not go on.",
            "Der Import kam nicht weiter.",
        );
        return Ok(());
    }
    match db::attempt(|| brought(run)) {
        Ok(found) => count(run, found),
        Err(error) if error.kind().status() < 500 => {
            run.state = FAILED.to_owned();
            run.reason = error.message().to_owned();
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

fn tell(run: &ImportRun) -> Result<()> {
    let is_quick = dates::now() - run.created_at < QUICK_SECONDS;
    let is_seen = access::may(run.project_id, &run.user_id, Level::Viewer)?;
    match run.state.as_str() {
        DONE if is_seen && !is_quick => signals::import_done(run),
        FAILED if is_seen => signals::import_failed(run),
        _ => Ok(()),
    }
}

fn locked(id: i64) -> Result<()> {
    let _held: Option<(i64,)> = db::statement(LOCK).bind(id).one()?;
    Ok(())
}

pub fn carry(step: &ImportStep) -> Result<()> {
    locked(step.run)?;
    let held = ImportRun::find(Id::from(step.run))?;
    let is_next = |run: &ImportRun| run.state == RUNNING && run.part.0.from == step.from;
    let Some(mut run) = held.filter(is_next) else {
        return Ok(());
    };
    let (person, language) = (run.user_id.clone(), run.language.clone());
    fail::speaking(Some(language), || {
        access::acting_as(&person, || {
            carried(&mut run)?;
            tell(&run)
        })
    })?;
    let run = run.update()?;
    live::changed(&Project::item(run.project_id))?;
    match run.state == RUNNING {
        true => jobs::CARRY_IMPORT.enqueue(&ImportStep {
            run: step.run,
            from: run.part.0.from,
        }),
        false => Ok(()),
    }
}

pub fn drop(gone: &ImportFile) -> Result<()> {
    db::statement(r#"DELETE FROM "import_run" WHERE "id" = $1"#)
        .bind(gone.run)
        .execute()?;
    blobs::release(&gone.file)
}

pub fn change(project: i64, id: i64, word: &str) -> Result<()> {
    access::require(project, Level::Member)?;
    locked(id)?;
    let is_it = |run: &ImportRun| run.id.get() == id;
    let mut run = mine(project)?
        .into_iter()
        .find(is_it)
        .ok_or_else(fail::not_found)?;
    let state = match (word, run.state.as_str()) {
        ("stop", RUNNING) => STOPPED,
        ("resume", STOPPED | FAILED) => RUNNING,
        ("close", STOPPED | FAILED | DONE) => SEEN,
        _ => return Ok(()),
    };
    run.state = state.to_owned();
    run.reason = String::new();
    let from = run.part.0.from;
    run.update()?;
    match state == RUNNING {
        true => jobs::CARRY_IMPORT.enqueue(&ImportStep { run: id, from }),
        false => Ok(()),
    }
}
