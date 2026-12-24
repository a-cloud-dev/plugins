use acloud::db::statement;
use acloud::prelude::*;

use crate::shelf::Held;
use crate::tables::{Change, NewChange};
use crate::text;

const ROWS: usize = 200;

pub struct Step {
    pub id: String,
    pub action: String,
    pub person: String,
}

#[derive(Clone)]
pub struct Now {
    pub scope: i64,
    pub uid: String,
    pub name: String,
    pub etag: String,
    pub photo: Option<Id>,
    pub text: String,
}

pub struct Event {
    pub old: Option<Held>,
    pub now: Option<Now>,
}

impl Step {
    pub fn new(action: &str) -> Result<Self> {
        Ok(Self {
            id: Uuid::random().to_string(),
            action: action.to_owned(),
            person: me()?.id,
        })
    }

    pub fn elsewhere() -> Result<Self> {
        Ok(Self {
            id: String::new(),
            action: String::new(),
            person: me()?.id,
        })
    }

    pub fn again(action: &str, given: &str) -> Result<Self> {
        let mut step = Self::new(action)?;
        let known: Option<(String,)> = statement(
            "SELECT step FROM change WHERE step = $1 AND person = $2 AND action = $3
               AND at > now() - interval '1 hour' LIMIT 1",
        )
        .bind(text::cut(given, 100).to_owned())
        .bind(step.person.clone())
        .bind(action.to_owned())
        .one()?;
        if let Some((id,)) = known.filter(|_| !given.is_empty()) {
            step.id = id;
        }
        Ok(step)
    }
}

fn says_the_same(old: &str, new: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| !line.starts_with("REV") && !line.starts_with("PRODID"))
            .map(str::to_owned)
            .collect()
    };
    words(old) == words(new)
}

impl Event {
    fn changes_nothing(&self) -> bool {
        match (&self.old, &self.now) {
            (Some(old), Some(now)) => old.photo == now.photo && says_the_same(&old.data, &now.text),
            (old, now) => old.is_none() && now.is_none(),
        }
    }

    fn row(self, step: &Step, at: Timestamp) -> Option<NewChange> {
        let old = self.old.filter(|old| old.scope != 0);
        let now = self.now.filter(|now| now.scope != 0);
        let kind = match (&old, &now) {
            (None, Some(_)) => "created",
            (Some(_), Some(_)) => "changed",
            (Some(_), None) => "removed",
            (None, None) => return None,
        };
        let scopes = [
            old.as_ref().map(|old| old.scope),
            now.as_ref().map(|now| now.scope),
        ];
        let scope = scopes.into_iter().flatten().min()?;
        let uid = now.as_ref().map(|now| now.uid.clone());
        let name = now.as_ref().map(|now| now.name.clone());
        let known = old.as_ref();
        Some(NewChange {
            book: Id::from(scope.abs()),
            scope,
            uid: uid.or_else(|| known.map(|old| old.uid.clone()))?,
            name: name.or_else(|| known.map(|old| old.name.clone()))?,
            kind: kind.to_owned(),
            before_etag: known.map(|old| old.etag.clone()).unwrap_or_default(),
            photo: known.and_then(|old| old.photo),
            before: old.map(|old| old.data),
            etag: now.map(|now| now.etag).unwrap_or_default(),
            step: step.id.clone(),
            action: step.action.clone(),
            person: step.person.clone(),
            at,
            undone: false,
        })
    }
}

pub fn note(step: &Step, events: Vec<Event>, at: Timestamp) -> Result<()> {
    let real = events.into_iter().filter(|event| !event.changes_nothing());
    let mut rows = real.filter_map(|event| event.row(step, at)).peekable();
    while rows.peek().is_some() {
        Change::insert_all(rows.by_ref().take(ROWS).collect::<Vec<_>>())?;
    }
    Ok(())
}

pub fn purge() -> Result<()> {
    statement("DELETE FROM change WHERE at < now() - interval '30 days'").execute()?;
    Ok(())
}
