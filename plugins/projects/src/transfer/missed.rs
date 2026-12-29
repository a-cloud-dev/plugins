use super::import::ImportNote;
use super::losses::short;
use crate::fail;

const SHOWN: usize = 5;
const MOST_NAMES: usize = 1000;

#[acloud::data]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lack {
    Person,
    Sprint,
    Component,
    Version,
    Field,
    Value,
    Link,
    Parent,
}

#[acloud::data]
#[derive(Clone)]
pub struct Lacking {
    pub what: Lack,
    pub row: u64,
    pub last: u64,
    pub rows: u64,
    pub names: Vec<String>,
}

impl Lack {
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Person => (
                "People who are not members were left out",
                "Personen, die keine Mitglieder sind, wurden weggelassen",
            ),
            Self::Sprint => (
                "Sprints the project does not have were left out",
                "Sprints, die das Projekt nicht hat, wurden weggelassen",
            ),
            Self::Component => (
                "Components the project does not have were left out",
                "Komponenten, die das Projekt nicht hat, wurden weggelassen",
            ),
            Self::Version => (
                "Versions the project does not have were left out",
                "Versionen, die das Projekt nicht hat, wurden weggelassen",
            ),
            Self::Field => (
                "Fields the project does not have were left out",
                "Felder, die das Projekt nicht hat, wurden weggelassen",
            ),
            Self::Value => (
                "Values that do not fit their field were left out",
                "Werte, die nicht in ihr Feld passen, wurden weggelassen",
            ),
            Self::Link => (
                "Links to issues that are not in this project were left out",
                "Verknüpfungen zu Vorgängen, die nicht in diesem Projekt sind, wurden weggelassen",
            ),
            Self::Parent => (
                "Parents that are not here or do not fit were left out",
                "Elternvorgänge, die nicht da sind oder nicht passen, wurden weggelassen",
            ),
        }
    }
}

impl Lacking {
    fn message(&self) -> String {
        let quoted = |open: char, close: char| {
            let names = self.names.iter().take(SHOWN);
            let names = names.map(|name| format!("{open}{}{close}", short(name)));
            names.collect::<Vec<_>>().join(", ")
        };
        let rest = self.names.len().saturating_sub(SHOWN);
        let is_full = self.names.len() == MOST_NAMES;
        let (more, weitere) = match (rest, is_full) {
            (0, _) => (String::new(), String::new()),
            (_, true) => (
                format!(" and at least {rest} more"),
                format!(" und mindestens {rest} weitere"),
            ),
            _ => (format!(" and {rest} more"), format!(" und {rest} weitere")),
        };
        let (english, german) = self.what.words();
        fail::pick(
            &format!("{english}: {}{more}.", quoted('“', '”')),
            &format!("{german}: {}{weitere}.", quoted('„', '“')),
        )
    }

    fn joined(&mut self, names: Vec<String>) {
        for name in names {
            if self.names.len() < MOST_NAMES && !self.names.contains(&name) {
                self.names.push(name);
            }
        }
    }
}

pub fn add(held: &mut Vec<Lacking>, more: Lacking) {
    let Some(same) = held.iter_mut().find(|one| one.what == more.what) else {
        held.push(more);
        return;
    };
    same.rows += match same.last == more.row {
        true => more.rows - 1,
        false => more.rows,
    };
    same.row = same.row.min(more.row);
    same.last = more.last;
    same.joined(more.names);
}

pub fn one(what: Lack, row: u64, name: &str) -> Lacking {
    Lacking {
        what,
        row,
        last: row,
        rows: 1,
        names: vec![name.to_owned()],
    }
}

pub fn notes(held: &[Lacking]) -> Vec<ImportNote> {
    let note = |lacking: &Lacking| ImportNote {
        row: lacking.row,
        message: lacking.message(),
        n: lacking.rows - 1,
    };
    held.iter().map(note).collect()
}
