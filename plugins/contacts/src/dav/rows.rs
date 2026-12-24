use acloud::prelude::Timestamp;

use super::books::Book;
use super::multistatus::Row;
use super::path::{encode_segment, principal};
use super::props::Known;
use super::xml::write::{escape_into, int_element, raw_element, text_element};
use crate::dates::Date;
use crate::shelf::{Head, LARGEST_CARD, Right};

const TOKEN: &str = "http://sabre.io/ns/sync/";
const REPORTS: &str = "<d:supported-report><d:report><card:addressbook-query/></d:report></d:supported-report><d:supported-report><d:report><card:addressbook-multiget/></d:report></d:supported-report><d:supported-report><d:report><d:sync-collection/></d:report></d:supported-report>";
const DATA: &str = "<card:address-data-type content-type=\"text/vcard\" version=\"3.0\"/><card:address-data-type content-type=\"text/vcard\" version=\"4.0\"/>";
const COLLATIONS: &str = "<card:supported-collation>i;unicode-casemap</card:supported-collation>";
const PRIVILEGES: [&str; 6] = [
    "read",
    "write",
    "write-properties",
    "write-content",
    "bind",
    "unbind",
];
const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const CONTENT_TYPE: &str = "text/vcard; charset=utf-8";

pub fn sync_token(token: &str) -> String {
    format!("{TOKEN}{token}")
}

pub fn place_of(token: &str) -> Option<Option<&str>> {
    match token.trim() {
        "" => Some(None),
        token => token.strip_prefix(TOKEN).map(Some),
    }
}

pub fn http_date(seconds: i64) -> String {
    let date = Date::of(Timestamp::from_unix_seconds(seconds));
    let day = usize::try_from(date.number().rem_euclid(7)).unwrap_or_default();
    let month = usize::try_from(date.month).unwrap_or(1) - 1;
    let time = seconds.rem_euclid(86_400);
    format!(
        "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
        DAYS[day],
        date.day,
        MONTHS[month],
        date.year,
        time / 3_600,
        time / 60 % 60,
        time % 60
    )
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

pub struct BookRow<'a> {
    pub book: &'a Book,
    pub base: &'a str,
    pub account: &'a str,
}

impl BookRow<'_> {
    fn can_write(&self) -> bool {
        self.book.shelf.right >= Right::Edit
    }

    fn privileges(&self, out: &mut String) {
        let count = if self.can_write() {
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
        let shelf = &self.book.shelf;
        match self.book.owner {
            Some(_) => format!("{} ({})", shelf.name, shelf.owner_name),
            None => shelf.name.clone(),
        }
    }

    fn more(&self, prop: Known, out: &mut String) -> bool {
        let description = &self.book.shelf.description;
        match (prop, &self.book.owner) {
            (Known::Description, _) if !description.is_empty() => {
                text_element(out, "card:addressbook-description", description);
            }
            (Known::OwnerPrincipal, Some(owner)) => {
                text_element(out, "oc:owner-principal", &principal(owner));
            }
            (Known::ReadOnly, Some(_)) => {
                int_element(out, "oc:read-only", i64::from(!self.can_write()));
            }
            _ => return false,
        }
        true
    }
}

impl Row for BookRow<'_> {
    fn href(&self, out: &mut String) {
        out.push_str(self.base);
        encode_segment(out, &self.book.segment);
        out.push('/');
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        let token = &self.book.shelf.token;
        match prop {
            Known::ResourceType => {
                raw_element(out, "d:resourcetype", "<d:collection/><card:addressbook/>");
            }
            Known::DisplayName => text_element(out, "d:displayname", &self.title()),
            Known::GetCtag => text_element(out, "cs:getctag", &sync_token(token)),
            Known::SyncToken => text_element(out, "d:sync-token", &sync_token(token)),
            Known::SupportedReportSet => raw_element(out, "d:supported-report-set", REPORTS),
            Known::SupportedData => raw_element(out, "card:supported-address-data", DATA),
            Known::SupportedCollations => {
                raw_element(out, "card:supported-collation-set", COLLATIONS);
            }
            Known::CurrentUserPrivilegeSet => self.privileges(out),
            Known::CurrentUserPrincipal => {
                link(out, "d:current-user-principal", &principal(self.account));
            }
            Known::Owner => {
                let owner = self.book.owner.as_deref();
                link(out, "d:owner", &principal(owner.unwrap_or(self.account)));
            }
            Known::MaxResourceSize => {
                let largest = i64::try_from(LARGEST_CARD).unwrap_or(i64::MAX);
                int_element(out, "card:max-resource-size", largest);
            }
            other => return self.more(other, out),
        }
        true
    }
}

pub struct CardRow<'a> {
    pub prefix: &'a str,
    pub head: &'a Head,
    pub data: Option<&'a str>,
}

impl Row for CardRow<'_> {
    fn href(&self, out: &mut String) {
        out.push_str(self.prefix);
        encode_segment(out, &self.head.uri);
    }

    fn write(&self, prop: Known, out: &mut String) -> bool {
        let head = self.head;
        match prop {
            Known::ResourceType => out.push_str("<d:resourcetype/>"),
            Known::ETag => raw_element(out, "d:getetag", &format!("\"{}\"", head.etag)),
            Known::ContentLength => int_element(out, "d:getcontentlength", head.size),
            Known::ContentType => text_element(out, "d:getcontenttype", CONTENT_TYPE),
            Known::LastModified => {
                text_element(out, "d:getlastmodified", &http_date(head.changed));
            }
            Known::AddressData => {
                let Some(data) = self.data else {
                    return false;
                };
                out.push_str("<card:address-data>");
                push_lines(out, data);
                out.push_str("</card:address-data>");
            }
            _ => return false,
        }
        true
    }
}

fn push_lines(out: &mut String, data: &str) {
    let mut lines = data.split('\r');
    if let Some(first) = lines.next() {
        escape_into(out, first);
    }
    for line in lines {
        out.push_str("&#13;");
        escape_into(out, line);
    }
}

#[cfg(test)]
mod tests {
    use super::http_date;

    #[test]
    fn dates_are_written_as_the_web_wants_them() {
        assert_eq!(http_date(784_111_777), "Sun, 06 Nov 1994 08:49:37 GMT");
        assert_eq!(http_date(1_798_100_000), "Thu, 24 Dec 2026 08:13:20 GMT");
    }
}
