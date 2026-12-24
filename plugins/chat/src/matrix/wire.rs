use std::collections::BTreeMap;

use acloud::serde_json::{self, Value, json};

#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub method: String,
    pub path: String,
    pub query: String,
    pub media_type: String,
    pub body: Vec<u8>,
    pub stored: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Carried {
    Bytes(Vec<u8>),
    Stored(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub media_type: String,
    pub name: Option<String>,
    pub body: Carried,
    pub wait: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

pub type Answered<T = Reply> = Result<T, Refusal>;

impl Reply {
    pub fn with(status: u16, value: &Value) -> Self {
        Self {
            status,
            media_type: "application/json".to_owned(),
            name: None,
            body: Carried::Bytes(value.to_string().into_bytes()),
            wait: None,
        }
    }
}

impl From<Value> for Reply {
    fn from(value: Value) -> Self {
        Self::with(200, &value)
    }
}

impl From<Refusal> for Reply {
    fn from(refusal: Refusal) -> Self {
        let body = json!({ "errcode": refusal.code, "error": refusal.message });
        Self::with(refusal.status, &body)
    }
}

impl Refusal {
    pub fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    pub fn forbidden(message: &str) -> Self {
        Self::new(403, "M_FORBIDDEN", message)
    }

    pub fn missing(message: &str) -> Self {
        Self::new(404, "M_NOT_FOUND", message)
    }

    pub fn invalid(message: &str) -> Self {
        Self::new(400, "M_INVALID_PARAM", message)
    }

    pub fn absent(name: &str) -> Self {
        Self::new(400, "M_MISSING_PARAM", format!("Missing {name}"))
    }

    pub fn unrecognized() -> Self {
        Self::new(404, "M_UNRECOGNIZED", "Unrecognized request")
    }

    pub fn nobody() -> Self {
        Self::new(401, "M_MISSING_TOKEN", "Missing access token")
    }
}

pub fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        let pair = bytes.get(at + 1..at + 3);
        let hex = pair
            .filter(|pair| pair.iter().all(u8::is_ascii_hexdigit))
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (byte, hex) {
            (b'%', Some(value)) => {
                out.push(value);
                at += 2;
            }
            _ => out.push(*byte),
        }
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn asked(text: &str) -> String {
    decoded(&text.replace('+', " "))
}

impl Ask {
    pub fn json(&self) -> Answered<Value> {
        if self.body.is_empty() {
            return Ok(json!({}));
        }
        serde_json::from_slice(&self.body)
            .map_err(|_| Refusal::new(400, "M_NOT_JSON", "The body is not JSON"))
    }

    pub fn asked(&self) -> BTreeMap<String, String> {
        self.query
            .split('&')
            .filter(|part| !part.is_empty())
            .map(|part| part.split_once('=').unwrap_or((part, "")))
            .map(|(name, value)| (asked(name), asked(value)))
            .collect()
    }
}

pub fn text<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    value.pointer(pointer).and_then(Value::as_str)
}
