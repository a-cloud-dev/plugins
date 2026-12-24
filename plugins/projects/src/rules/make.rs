use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::given::{Making, Spending, Tie, read};
use super::{Turn, reach};
use crate::fail;
use crate::issue::copy::{self, CopyInput};
use crate::issue::create::{self, Draft};
use crate::issue::worklogs::{self, WorklogInput};
use crate::issue::{Loaded, links};
use crate::project::config;
use crate::tables::Issue;

const TITLE_LETTERS: usize = 255;

pub fn document(text: &str) -> Value {
    let line = |line: &str| match line.is_empty() {
        true => json!({"type": "paragraph"}),
        false => json!({"type": "paragraph", "content": [{"type": "text", "text": line}]}),
    };
    let lines: Vec<Value> = text.lines().map(line).collect();
    json!({"type": "doc", "content": lines})
}

impl Turn<'_> {
    pub fn title(&self, loaded: &Loaded, text: &str) -> Result<String> {
        let text = self.filled(loaded, text, str::to_owned)?;
        Ok(text.chars().take(TITLE_LETTERS).collect())
    }

    pub fn subtask(&self, loaded: &Loaded, summary: &str) -> Result<()> {
        let types = config::types(loaded.project.id.get())?;
        let own = types.iter().find(|t| t.id.get() == loaded.issue.type_id);
        let level = own.map_or(1, |kind| kind.level) + 1;
        let below = types.iter().find(|t| t.level == level).ok_or_else(|| {
            fail::invalid(
                "This issue cannot hold others.",
                "Dieser Vorgang kann keine anderen enthalten.",
            )
        })?;
        let draft = Draft {
            type_id: below.id.get(),
            summary: self.title(loaded, summary)?,
            parent_id: Some(loaded.issue.id.get()),
            ..Draft::default()
        };
        add(loaded, &draft).map(drop)
    }

    pub fn create(&self, loaded: &Loaded, argument: &str) -> Result<()> {
        let wanted: Making = read(argument)?;
        let kind = reach::kind_in(loaded.project.id.get(), wanted.kind)?;
        let text = self.filled(loaded, &wanted.description, str::to_owned)?;
        let draft = Draft {
            type_id: kind,
            summary: self.title(loaded, &wanted.summary)?,
            description: (!text.is_empty()).then(|| document(&text)),
            ..Draft::default()
        };
        let made = add(loaded, &draft)?;
        if wanted.tie.is_empty() {
            return Ok(());
        }
        links::tie(loaded, &made, &wanted.tie)
    }

    pub fn log(&self, loaded: &Loaded, argument: &str) -> Result<()> {
        let wanted: Spending = read(argument)?;
        let note = self.filled(loaded, &wanted.note, str::to_owned)?;
        let input = WorklogInput {
            minutes: wanted.minutes,
            worked_on: None,
            note: note.chars().take(500).collect(),
        };
        worklogs::write(loaded, &input)
    }
}

fn add(loaded: &Loaded, draft: &Draft) -> Result<Issue> {
    let draft = create::begun(&loaded.project, draft)?;
    create::insert(&loaded.project, &draft)
}

pub fn link(loaded: &Loaded, argument: &str) -> Result<()> {
    let wanted: Tie = read(argument)?;
    let target = reach::issue_of(&wanted.key)?
        .ok_or_else(|| fail::invalid("Unknown issue.", "Unbekannter Vorgang."))?;
    links::tie(loaded, &target, &wanted.kind)
}

pub fn clone(loaded: &Loaded) -> Result<()> {
    let input = CopyInput {
        summary: loaded.issue.summary.clone(),
        ..CopyInput::default()
    };
    copy::made(loaded, &input).map(drop)
}
