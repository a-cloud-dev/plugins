use std::borrow::Cow;

use acloud::prelude::*;

use crate::tables::{Activity, NewActivity, NewStatusLog, Status, StatusLog};
use crate::{access, dates};

const OWN: &str = "own:";

pub fn activity(issue: i64, field: &str, old: Option<String>, new: Option<String>) -> Result<()> {
    Activity::insert(NewActivity {
        issue_id: issue,
        actor_id: access::person(),
        at: dates::now(),
        field: field.to_owned(),
        old_value: old,
        new_value: new,
    })?;
    Ok(())
}

pub fn entered(issue: i64, status: &Status) -> Result<()> {
    StatusLog::insert(NewStatusLog {
        issue_id: issue,
        status_id: status.id.get(),
        category: status.category.clone(),
        at: dates::now(),
    })?;
    Ok(())
}

#[derive(Default)]
pub struct Changes(Vec<(Cow<'static, str>, Option<String>, Option<String>)>);

impl Changes {
    pub fn note(&mut self, field: &'static str, old: Option<String>, new: Option<String>) {
        if old != new {
            self.0.push((field.into(), old, new));
        }
    }

    pub fn own(&mut self, name: &str, old: Option<String>, new: Option<String>) {
        self.0.push((format!("{OWN}{name}").into(), old, new));
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn fields(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|(field, ..)| match field.starts_with(OWN) {
                true => "fields".to_owned(),
                false => field.to_string(),
            })
            .collect()
    }

    pub fn save(self, issue: i64) -> Result<()> {
        for (field, old, new) in self.0 {
            activity(issue, &field, old, new)?;
        }
        Ok(())
    }
}
