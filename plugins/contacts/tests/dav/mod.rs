mod books;
mod cards;
mod phones;
mod reports;
mod writers;

use acloud::http::Response;
use acloud::serve::Served;
use acloud::testing::TestApp;

use crate::kit::Kit;

pub const HOME: &str = "/remote.php/dav/addressbooks/users/ada/";
pub const BOOK: &str = "/remote.php/dav/addressbooks/users/ada/contacts/";
pub const BENS: &str = "/remote.php/dav/addressbooks/users/ben/";

pub fn count(text: &str, part: &str) -> usize {
    text.matches(part).count()
}

pub fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let (_, rest) = text.split_once(from).expect("start");
    rest.split_once(to).expect("end").0
}

pub fn ask(
    app: &mut TestApp,
    line: (&str, &str),
    headers: &[(&str, &str)],
    body: &[u8],
) -> Response {
    let headers = headers.iter();
    let headers = headers.map(|(name, value)| (name.to_lowercase(), (*value).to_owned()));
    let asked = Served::handed(
        line.0.to_owned(),
        line.1.to_owned(),
        String::new(),
        headers.collect(),
        (body.to_vec(), None),
    );
    app.served(asked).expect("an answer")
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

impl Kit {
    pub fn dav(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        ask(&mut self.app, (method, path), headers, body.as_bytes())
    }

    pub fn put_card(&mut self, name: &str, data: &str) -> Response {
        self.dav("PUT", &format!("{BOOK}{name}"), &[], data)
    }

    #[track_caller]
    pub fn propfind(&mut self, path: &str, depth: &str, body: &str) -> String {
        let reply = self.dav("PROPFIND", path, &[("Depth", depth)], body);
        assert_eq!(reply.status, 207, "{}", reply.text());
        reply.text()
    }

    #[track_caller]
    pub fn report(&mut self, path: &str, body: &str) -> String {
        let reply = self.dav("REPORT", path, &[("Depth", "1")], body);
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
