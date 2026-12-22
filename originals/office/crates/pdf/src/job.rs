use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const REQUEST: &str = "request.json";
pub const REPLY: &str = "reply.json";
pub const INPUT: &str = "in.pdf";
pub const OUTPUT: &str = "out.pdf";

pub const ALLOWED_TOOLS: &[&str] = &[
    "doc_info",
    "doc_save",
    "doc_protect",
    "doc_unprotect",
    "doc_optimize",
    "doc_flatten",
    "doc_split",
    "page_render",
    "page_rotate",
    "page_delete",
    "page_move",
    "page_insert_blank",
    "page_insert_file",
    "page_extract",
    "text_lines",
    "text_find",
    "comment_add",
    "form_fields",
    "form_fill",
    "redact_mark",
    "redact_apply",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    pub tool: String,
    #[serde(default)]
    pub args: Value,
    #[serde(default = "yes")]
    pub on_doc: bool,
}

fn yes() -> bool {
    true
}

impl Step {
    pub fn new(tool: &str, args: Value) -> Self {
        Self {
            tool: tool.to_owned(),
            args,
            on_doc: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Request {
    pub password: Option<String>,
    pub steps: Vec<Step>,
    pub collect: Vec<String>,
    #[serde(default)]
    pub collect_new: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Reply {
    pub results: Vec<Value>,
}
