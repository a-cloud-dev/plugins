use crate::FieldState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageIcon {
    #[default]
    Error,
    Warning,
    Question,
    Status,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageButtons {
    #[default]
    Ok,
    OkCancel,
    YesNo,
    YesNoCancel,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub title: Option<String>,
    pub icon: MessageIcon,
    pub buttons: MessageButtons,
}

impl Message {
    pub fn plain(text: impl Into<String>) -> Message {
        Message {
            text: text.into(),
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Reset(Vec<String>),
    Print,
    GoToPage(usize),
    LaunchUrl(String),
    Submit(String),
    Focus(String),
    FocusField {
        name: String,
        object_id: u64,
    },
    Beep,
    Zoom(f64),
    Highlight(bool),
    SaveAs,
    OpenDoc(String),
    OpenAttachment {
        name: String,
        open: bool,
    },
    ShowPanel(Panel),
    SpawnTemplate {
        name: String,
        page: usize,
        rename: bool,
        overlay: bool,
    },
    SetTemplateHidden {
        name: String,
        hidden: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Bookmarks,
    Pages,
    Attachments,
    Signatures,
    Layers,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub execution_refused: bool,
    pub realm_untouched: bool,
    pub reset_limit_exceeded: bool,
    pub calculation_limit_exceeded: bool,
    pub rc: bool,
    pub value: String,
    pub value_set: bool,
    pub change: String,
    pub changed: Vec<FieldState>,
    pub formatted: std::collections::BTreeSet<String>,
    pub alerts: Vec<Message>,
    pub console: Vec<String>,
    pub requests: Vec<Request>,
    pub error: Option<String>,
    pub doc_errors: Vec<String>,
    pub result: Option<String>,
    pub timers: Vec<Timer>,
    pub layers: Vec<(usize, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    pub loop_iterations: u64,
    pub recursion: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            loop_iterations: 1_000_000,
            recursion: 256,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timer {
    pub id: u32,
    pub period_ms: u32,
    pub repeat: bool,
}
