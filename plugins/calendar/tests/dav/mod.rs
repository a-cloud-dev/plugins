mod calendars;
mod client;
mod dates;
mod imports;
mod objects;
mod outside;
mod reports;
pub mod scheduling;
mod sharing;
mod writers;

use acloud::http::Response;
use acloud::serve::Served;

use crate::common::World;

pub const HOME: &str = "/remote.php/dav/calendars/anna/";
pub const PERSONAL: &str = "/remote.php/dav/calendars/anna/personal/";

pub fn event(uid: &str, start: &str, extra: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:{start}\r\nDTEND:{start}\r\nSUMMARY:Event {uid}\r\n{extra}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

pub fn count(text: &str, part: &str) -> usize {
    text.matches(part).count()
}

pub fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let (_, rest) = text.split_once(from).expect("start");
    rest.split_once(to).expect("end").0
}

pub trait Reply {
    fn text(&self) -> String;
    fn header(&self, name: &str) -> String;
}

impl Reply for Response {
    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).expect("text")
    }

    fn header(&self, name: &str) -> String {
        let found = self.headers.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.clone()).unwrap_or_default()
    }
}

impl World {
    pub fn dav(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        let headers = headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
        let request = Served::handed(
            method.to_owned(),
            path.to_owned(),
            String::new(),
            headers.collect(),
            (body.as_bytes().to_vec(), None),
        );
        self.app.served(request).expect("an answer")
    }

    pub fn put(&mut self, name: &str, data: &str) -> Response {
        self.dav("PUT", &format!("{PERSONAL}{name}"), &[], data)
    }

    pub fn propfind(&mut self, path: &str, depth: &str, body: &str) -> String {
        let reply = self.dav("PROPFIND", path, &[("depth", depth)], body);
        assert_eq!(reply.status, 207, "{}", reply.text());
        reply.text()
    }

    pub fn report(&mut self, path: &str, body: &str) -> String {
        let reply = self.dav("REPORT", path, &[("depth", "1")], body);
        assert_eq!(reply.status, 207, "{}", reply.text());
        reply.text()
    }
}

pub fn sync(token: &str) -> String {
    format!(
        r#"<d:sync-collection xmlns:d="DAV:"><d:sync-token>{token}</d:sync-token><d:sync-level>1</d:sync-level><d:prop><d:getetag/></d:prop></d:sync-collection>"#
    )
}

pub fn token(answer: &str) -> String {
    between(answer, "<d:sync-token>", "</d:sync-token>").to_owned()
}

pub const MARCH: &str = r#"<c:calendar-query xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:d="DAV:"><d:prop><d:getetag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"><c:time-range start="20260301T000000Z" end="20260401T000000Z"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>"#;
