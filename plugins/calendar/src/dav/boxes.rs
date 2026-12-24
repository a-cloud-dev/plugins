use acloud::http::Response;

use super::multistatus::{Multistatus, Plan, Row};
use super::path::encode_segment;
use super::props::Known;
use super::refusal::{Answer, Refusal};
use super::rows::{http_date, push_lines};
use super::xml::write::{int_element, raw_element, text_element};
use super::{Call, plain};
use crate::store::{self, Received};

const PRIVILEGES: &str = "<d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege><d:privilege><d:bind/></d:privilege><d:privilege><d:unbind/></d:privilege>";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Inbox,
    Outbox,
}

impl Kind {
    pub fn of(name: &str) -> Option<Self> {
        match name {
            "inbox" => Some(Self::Inbox),
            "outbox" => Some(Self::Outbox),
            _ => None,
        }
    }

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Inbox => ("inbox", "Inbox"),
            Self::Outbox => ("outbox", "Outbox"),
        }
    }
}

struct BoxRow<'a> {
    base: &'a str,
    kind: Kind,
}

impl Row for BoxRow<'_> {
    fn href(&self, out: &mut String) {
        out.push_str(self.base);
        out.push_str(self.kind.words().0);
        out.push('/');
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        let (name, title) = self.kind.words();
        match prop {
            Known::ResourceType => {
                let inner = format!("<d:collection/><cal:schedule-{name}/>");
                raw_element(out, "d:resourcetype", &inner);
            }
            Known::DisplayName => text_element(out, "d:displayname", title),
            Known::CurrentUserPrivilegeSet => {
                raw_element(out, "d:current-user-privilege-set", PRIVILEGES);
            }
            _ => return false,
        }
        true
    }
}

struct LetterRow<'a> {
    base: &'a str,
    letter: &'a Received,
    data: Option<&'a str>,
}

fn content_type(letter: &Received) -> String {
    format!("text/calendar; charset=utf-8; method={}", letter.method)
}

impl Row for LetterRow<'_> {
    fn href(&self, out: &mut String) {
        out.push_str(self.base);
        out.push_str("inbox/");
        encode_segment(out, &self.letter.name);
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        let letter = self.letter;
        match prop {
            Known::ResourceType => out.push_str("<d:resourcetype/>"),
            Known::ETag => raw_element(out, "d:getetag", &format!("\"{}\"", letter.id)),
            Known::ContentLength => {
                int_element(out, "d:getcontentlength", i64::from(letter.size));
            }
            Known::ContentType => text_element(out, "d:getcontenttype", &content_type(letter)),
            Known::LastModified => {
                text_element(out, "d:getlastmodified", &http_date(letter.at));
            }
            Known::CalendarData => {
                let Some(data) = self.data else {
                    return false;
                };
                out.push_str("<cal:calendar-data>");
                push_lines(out, data);
                out.push_str("</cal:calendar-data>");
            }
            _ => return false,
        }
        true
    }
}

pub fn push_both(call: &Call, multistatus: &mut Multistatus<'_>) {
    for kind in [Kind::Inbox, Kind::Outbox] {
        multistatus.push(&BoxRow {
            base: &call.base,
            kind,
        });
    }
}

fn push_letter(
    call: &Call,
    plan: &Plan,
    multistatus: &mut Multistatus<'_>,
    letter: &Received,
) -> Answer<()> {
    let data = if plan.wants(Known::CalendarData) {
        Some(store::letter_text(letter)?)
    } else {
        None
    };
    multistatus.push(&LetterRow {
        base: &call.base,
        letter,
        data: data.as_deref(),
    });
    Ok(())
}

pub fn list(call: &Call, plan: &Plan, kind: Kind, is_deep: bool) -> Answer<Response> {
    let mut multistatus = Multistatus::new(plan);
    multistatus.push(&BoxRow {
        base: &call.base,
        kind,
    });
    if kind == Kind::Inbox && is_deep {
        for letter in &store::letters()? {
            push_letter(call, plan, &mut multistatus, letter)?;
        }
    }
    multistatus.finish()
}

fn inside(kind: Kind, name: &str) -> Answer<Received> {
    match kind {
        Kind::Inbox => Ok(store::letter(name)?),
        Kind::Outbox => Err(Refusal::not_found()),
    }
}

pub fn single(call: &Call, plan: &Plan, kind: Kind, name: &str) -> Answer<Response> {
    let letter = inside(kind, name)?;
    let mut multistatus = Multistatus::new(plan);
    push_letter(call, plan, &mut multistatus, &letter)?;
    multistatus.finish()
}

pub fn get(kind: Kind, name: &str, is_head: bool) -> Answer<Response> {
    let letter = inside(kind, name)?;
    let body = if is_head {
        String::new()
    } else {
        store::letter_text(&letter)?
    };
    let mut response = Response::new(200, &content_type(&letter), body);
    let etag = ("etag".to_owned(), format!("\"{}\"", letter.id));
    response.headers.push(etag);
    Ok(response)
}

pub fn delete(kind: Kind, name: &str) -> Answer<Response> {
    let letter = inside(kind, name)?;
    store::drop_letter(&letter.name)?;
    Ok(plain(204, &[]))
}
