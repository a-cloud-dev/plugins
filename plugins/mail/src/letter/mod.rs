mod html;
mod quote;
mod words;
mod write;

use acloud::blobs::Blob;
use acloud::prelude::*;

pub use html::html_of;
pub use quote::{Quote, quote};
pub use words::{base64, text as encoded_words};
pub use write::write;

use crate::mailbox::Contact;
use crate::mime::Part;

pub enum Source {
    Blob(Blob),
    Part { blob: String, part: Box<Part> },
}

pub struct Enclosed {
    pub name: String,
    pub kind: String,
    pub id: Option<String>,
    pub source: Source,
}

pub struct Letter {
    pub from: Contact,
    pub to: Vec<Contact>,
    pub cc: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
    pub parent: Option<String>,
    pub references: Vec<String>,
    pub files: Vec<Enclosed>,
    pub message_id: String,
    pub date: Timestamp,
    pub is_automatic: bool,
}

pub fn new_id(from: &str) -> String {
    let domain = from
        .rsplit_once('@')
        .map_or("localhost", |(_, domain)| domain);
    format!("{}@{domain}", Uuid::random())
}

#[cfg(test)]
mod tests;
