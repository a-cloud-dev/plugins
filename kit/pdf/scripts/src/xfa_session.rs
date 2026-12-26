use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::Sender;
use std::time::Duration;

use crate::Limits;
use crate::idle::NEVER;
use crate::interaction::InteractiveEvent;
use crate::xfa::{XfaDoc, XfaEvent, XfaNode, XfaOutcome};

#[derive(Clone, Debug)]
pub struct Script {
    pub source: String,
    pub formcalc: bool,
    pub event: XfaEvent,
    pub root: Arc<XfaNode>,
    pub limits: Limits,
    pub timeout: Duration,
}

pub struct XfaSession;

impl XfaSession {
    pub fn new(_: XfaDoc) -> Self {
        Self
    }

    pub fn with_prompts(self, _: Sender<InteractiveEvent>, _: Arc<AtomicUsize>) -> Self {
        self
    }

    pub fn with_time_scale(self, _: u32) -> Self {
        self
    }

    pub fn run(&mut self, _: Script) -> XfaOutcome {
        XfaOutcome {
            notes: vec![NEVER.into()],
            ..XfaOutcome::default()
        }
    }
}
