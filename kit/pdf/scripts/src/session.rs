use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use crate::idle::untouched;
use crate::interaction::InteractiveEvent;
use crate::{DocInfo, Event, FieldState, Outcome};

#[derive(Clone)]
pub struct Job {
    pub script: String,
    pub event: Event,
    pub doc: DocInfo,
    pub fields: Arc<Vec<FieldState>>,
    pub doc_scripts: Vec<String>,
    pub calculations: Vec<(usize, String)>,
    pub timer: Option<u32>,
}

#[derive(Default)]
pub struct ScriptSession;

impl ScriptSession {
    pub fn start(&mut self, job: Job) -> Result<Receiver<InteractiveEvent>, String> {
        let (sender, receiver) = channel();
        sender
            .send(InteractiveEvent::Complete(untouched(&job.event)))
            .map_err(|error| error.to_string())?;
        Ok(receiver)
    }

    pub fn run(&mut self, job: Job, _: &[Option<String>]) -> Outcome {
        untouched(&job.event)
    }

    pub fn run_with_limit(&mut self, job: Job, _: &[Option<String>], _: Duration) -> Outcome {
        untouched(&job.event)
    }

    pub fn run_english_retry(&mut self, job: Job, _: Duration) -> Outcome {
        untouched(&job.event)
    }

    pub fn is_executing(&self) -> bool {
        false
    }

    pub fn is_pending(&self) -> bool {
        false
    }

    pub fn fresh_realm(&mut self) -> Self {
        Self
    }

    pub fn acknowledge_completion(&mut self) {}

    pub fn retire_timed_out_worker(&mut self) {}

    pub fn reset_after_refusal(&mut self) {}

    pub fn retire_changed_icons(&mut self, _: impl FnMut(u64) -> bool) {}

    pub fn retire_icon_handles(&mut self) {}

    pub fn stamp_fields(&mut self, _: &mut Arc<Vec<FieldState>>) {}

    pub fn sync_field_ids(&mut self, _: impl IntoIterator<Item = u64>) {}
}
