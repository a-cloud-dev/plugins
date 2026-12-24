use chrono::DateTime;

use super::multistatus::Row;
use super::path::{encode_segment, principal};
use super::props::Known;
use super::xml::write::{escape_into, int_element, raw_element, text_element};
use crate::store::{Access, Head, LARGEST_EVENT, shared_name};

const TOKEN: &str = "http://sabre.io/ns/sync/";
const REPORTS: &str = "<d:supported-report><d:report><cal:calendar-query/></d:report></d:supported-report><d:supported-report><d:report><cal:calendar-multiget/></d:report></d:supported-report><d:supported-report><d:report><d:sync-collection/></d:report></d:supported-report>";
const PRIVILEGES: [&str; 6] = [
    "read",
    "write",
    "write-properties",
    "write-content",
    "bind",
    "unbind",
];

pub fn sync_token(seq: i64) -> String {
    format!("{TOKEN}{seq}")
}

pub fn parse_token(token: &str) -> Option<i64> {
    let token = token.trim();
    if token.is_empty() {
        return Some(0);
    }
    token.strip_prefix(TOKEN)?.parse().ok()
}

pub fn http_date(seconds: i64) -> String {
    let at = DateTime::from_timestamp(seconds, 0).unwrap_or_default();
    at.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}

pub fn content_type(kind: &str) -> String {
    let kind = kind.to_lowercase();
    format!("text/calendar; charset=utf-8; component={kind}")
}

fn link(out: &mut String, tag: &str, href: &str) {
    let mut inner = String::new();
    text_element(&mut inner, "d:href", href);
    raw_element(out, tag, &inner);
}

pub struct HomeRow<'a> {
    pub base: &'a str,
    pub account: &'a str,
}

impl Row for HomeRow<'_> {
    fn href(&self, out: &mut String) {
        out.push_str(self.base);
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        match prop {
            Known::ResourceType => raw_element(out, "d:resourcetype", "<d:collection/>"),
            Known::DisplayName => text_element(out, "d:displayname", self.account),
            Known::CurrentUserPrincipal => {
                link(out, "d:current-user-principal", &principal(self.account));
            }
            Known::PrincipalUrl => link(out, "d:principal-URL", &principal(self.account)),
            _ => return false,
        }
        true
    }
}

pub struct CalendarRow<'a> {
    pub access: &'a Access,
    pub base: &'a str,
    pub account: &'a str,
    pub owner_name: &'a str,
}

impl CalendarRow<'_> {
    fn components(&self, out: &mut String) {
        out.push_str("<cal:supported-calendar-component-set>");
        for name in &self.access.calendar.components.0 {
            out.push_str("<cal:comp name=\"");
            escape_into(out, name);
            out.push_str("\"/>");
        }
        out.push_str("</cal:supported-calendar-component-set>");
    }

    fn privileges(&self, out: &mut String) {
        let count = if self.access.role.can_write() {
            PRIVILEGES.len()
        } else {
            1
        };
        out.push_str("<d:current-user-privilege-set>");
        for privilege in &PRIVILEGES[..count] {
            out.push_str("<d:privilege><d:");
            out.push_str(privilege);
            out.push_str("/></d:privilege>");
        }
        out.push_str("</d:current-user-privilege-set>");
    }

    fn title(&self) -> String {
        let title = &self.access.calendar.title;
        match self.access.owner_account {
            Some(_) => format!("{title} ({})", self.owner_name),
            None => title.clone(),
        }
    }

    fn sharing(&self, prop: Known, out: &mut String) -> bool {
        match (prop, &self.access.owner_account) {
            (Known::OwnerPrincipal, Some(owner)) => {
                text_element(out, "oc:owner-principal", &principal(owner));
            }
            (Known::ReadOnly, Some(_)) => {
                let is_read_only = !self.access.role.can_write();
                int_element(out, "oc:read-only", i64::from(is_read_only));
            }
            (Known::AllowedSharingModes, None) => {
                raw_element(out, "cs:allowed-sharing-modes", "<cs:can-be-shared/>");
            }
            _ => return false,
        }
        true
    }

    fn text(&self, prop: Known, out: &mut String) -> bool {
        let calendar = &self.access.calendar;
        let (tag, text) = match prop {
            Known::CalendarDescription => ("cal:calendar-description", &calendar.description),
            Known::CalendarColor => ("ic:calendar-color", &calendar.color),
            Known::CalendarTimezone => ("cal:calendar-timezone", &calendar.timezone),
            _ => return self.sharing(prop, out),
        };
        if text.is_empty() {
            return false;
        }
        text_element(out, tag, text);
        true
    }
}

impl Row for CalendarRow<'_> {
    fn href(&self, out: &mut String) {
        let name = &self.access.calendar.name;
        out.push_str(self.base);
        match &self.access.owner_account {
            Some(owner) => encode_segment(out, &shared_name(name, owner)),
            None => encode_segment(out, name),
        }
        out.push('/');
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        let calendar = &self.access.calendar;
        match prop {
            Known::ResourceType => {
                raw_element(out, "d:resourcetype", "<d:collection/><cal:calendar/>");
            }
            Known::DisplayName => text_element(out, "d:displayname", &self.title()),
            Known::GetCtag => text_element(out, "cs:getctag", &sync_token(calendar.seq)),
            Known::SyncToken => text_element(out, "d:sync-token", &sync_token(calendar.seq)),
            Known::SupportedReportSet => raw_element(out, "d:supported-report-set", REPORTS),
            Known::CurrentUserPrivilegeSet => self.privileges(out),
            Known::Owner => {
                let owner = self.access.owner_account.as_deref();
                link(out, "d:owner", &principal(owner.unwrap_or(self.account)));
            }
            Known::SupportedComponents => self.components(out),
            Known::MaxResourceSize => {
                let largest = i64::try_from(LARGEST_EVENT).unwrap_or(i64::MAX);
                int_element(out, "cal:max-resource-size", largest);
            }
            other => return self.text(other, out),
        }
        true
    }
}

pub struct EventRow<'a> {
    pub prefix: &'a str,
    pub head: &'a Head,
    pub data: Option<&'a str>,
}

impl Row for EventRow<'_> {
    fn href(&self, out: &mut String) {
        out.push_str(self.prefix);
        encode_segment(out, &self.head.name);
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        let head = self.head;
        match prop {
            Known::ResourceType => out.push_str("<d:resourcetype/>"),
            Known::ETag => raw_element(out, "d:getetag", &format!("\"{}\"", head.etag())),
            Known::ContentLength => {
                int_element(out, "d:getcontentlength", i64::from(head.size));
            }
            Known::ContentType => {
                text_element(out, "d:getcontenttype", &content_type(&head.kind));
            }
            Known::LastModified => {
                text_element(out, "d:getlastmodified", &http_date(head.changed));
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

pub fn push_lines(out: &mut String, data: &str) {
    let mut lines = data.split('\r');
    if let Some(first) = lines.next() {
        escape_into(out, first);
    }
    for line in lines {
        out.push_str("&#13;");
        escape_into(out, line);
    }
}
