use std::sync::Arc;

use crate::{DocInfo, Event, FieldState, Limits, Outcome};

pub(crate) const NEVER: &str = "scripts are never run";

pub(crate) fn untouched(event: &Event) -> Outcome {
    Outcome {
        realm_untouched: true,
        rc: true,
        value: event.value.clone(),
        change: event.change.clone(),
        error: Some(NEVER.into()),
        ..Outcome::default()
    }
}

pub fn run(
    _: &str,
    event: &Event,
    _: &DocInfo,
    _: &[FieldState],
    _: &[String],
    _: Limits,
) -> Outcome {
    untouched(event)
}

pub fn run_shared(
    _: &str,
    event: &Event,
    _: &DocInfo,
    _: Arc<Vec<FieldState>>,
    _: &[String],
    _: Limits,
) -> Outcome {
    untouched(event)
}

pub fn run_shared_calculations(
    _: &str,
    event: &Event,
    _: &DocInfo,
    _: Arc<Vec<FieldState>>,
    _: &[String],
    _: &[(usize, String)],
    _: Limits,
) -> Outcome {
    untouched(event)
}

pub fn set_date_names(
    _: [&'static str; 12],
    _: [&'static str; 12],
    _: [&'static str; 7],
    _: [&'static str; 7],
) {
}

pub fn with_english_printd<R>(_: bool, run: impl FnOnce() -> R) -> R {
    run()
}
