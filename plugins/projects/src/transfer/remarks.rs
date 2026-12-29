use super::import::ImportNote;
use super::missed::{self, Lacking};
use crate::fail;
use crate::tables::ImportRun;

const MOST_TOLD: usize = 500;

#[acloud::data]
#[derive(Default, Clone)]
pub struct Remarks {
    pub told: Vec<ImportNote>,
    pub missed: Vec<Lacking>,
}

#[acloud::data]
pub struct ImportView {
    pub id: i64,
    pub name: String,
    pub state: String,
    pub reason: String,
    pub done: i64,
    pub total: i64,
    pub created: i64,
    pub known: i64,
    pub failed: Vec<ImportNote>,
    pub notes: Vec<ImportNote>,
}

impl From<ImportRun> for ImportView {
    fn from(run: ImportRun) -> Self {
        let Remarks { told, missed } = run.notes.0;
        let mut notes = told;
        notes.extend(missed::notes(&missed));
        notes.sort_by_key(|note| note.row);
        Self {
            id: run.id.get(),
            name: run.name,
            state: run.state,
            reason: run.reason,
            done: run.part.0.from as i64,
            total: run.total,
            created: run.created,
            known: run.known,
            failed: run.failed.0,
            notes,
        }
    }
}

pub fn gather(held: &mut Vec<ImportNote>, notes: Vec<ImportNote>) {
    for note in notes {
        match held.iter_mut().find(|told| told.message == note.message) {
            Some(told) => {
                told.row = told.row.min(note.row);
                told.n += note.n + 1;
            }
            None => held.push(note),
        }
    }
    held.sort_by_key(|told| told.row);
}

pub fn shortened(told: &mut Vec<ImportNote>) {
    let rest = told.split_off(told.len().min(MOST_TOLD));
    if !rest.is_empty() {
        let n: u64 = rest.iter().map(|one| one.n + 1).sum();
        let message = fail::pick(
            &format!("{n} more rows have a remark that finds no room here."),
            &format!("{n} weitere Zeilen haben einen Hinweis, der hier keinen Platz findet."),
        );
        told.push(ImportNote {
            row: 0,
            message,
            n: 0,
        });
    }
}
