use std::sync::Arc;
use std::time::Duration;

use crate::{Message, Panel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XfaKind {
    Form,
    Subform,
    Field,
    ExclGroup,
    Draw,
    Area,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XfaNode {
    pub name: String,
    pub som: String,
    pub kind: Option<XfaKind>,
    pub value: String,
    pub numeric: bool,
    pub presence: String,
    pub access: String,
    pub repeatable: bool,
    pub occur_min: usize,
    pub occur_max: Option<usize>,
    pub index: usize,
    pub children: Vec<XfaNode>,
    pub formatted: Option<String>,
    pub props: Arc<XfaProps>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XfaEvent {
    pub activity: String,
    pub target: String,
    pub new_text: String,
    pub prev_text: String,
    pub answers: Vec<Option<String>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XfaDoc {
    pub file_name: String,
    pub page: usize,
    pub page_count: usize,
    pub highlight: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum XfaEffect {
    SetValue { som: String, value: String },
    SetPresence { som: String, presence: String },
    SetAccess { som: String, access: String },
    AddInstance { som: String },
    RemoveInstance { som: String },
    MessageBox(Message),
    ResetData(Vec<String>),
    OpenAttachment { name: String, open: bool },
    ShowPanel(Panel),
    Print,
    SaveAs,
    LaunchUrl(String),
    SetFocus(String),
    Beep,
    Recalculate,
    Relayout,
    Highlight(bool),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XfaOutcome {
    pub effects: Vec<XfaEffect>,
    pub console: Vec<String>,
    pub error: Option<String>,
    pub result: Option<String>,
    pub result_bool: Option<bool>,
    pub notes: Vec<String>,
    pub abandoned: bool,
    pub messages: usize,
    pub waited: Duration,
}

pub const MAX_CONSOLE: usize = 1_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XfaProp {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub text: Option<Arc<str>>,
    pub children: Vec<XfaProp>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XfaProps {
    pub attrs: Vec<(String, String)>,
    pub elements: Vec<XfaProp>,
}
