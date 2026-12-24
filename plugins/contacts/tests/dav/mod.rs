mod books;
mod cards;
mod phones;
mod reports;

use acloud::http::Response;
use acloud::testing::TestApp;
use contacts::dav::{Request, Who, answer};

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
    account: &str,
    line: (&str, &str),
    headers: &[(&str, &str)],
    body: &[u8],
) -> Response {
    let headers = headers.iter();
    let headers = headers.map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
    let request = Request {
        method: line.0.to_owned(),
        path: line.1.to_owned(),
        headers: headers.collect(),
        body: body.to_vec(),
        is_too_large: false,
    };
    let accounts = |ids: &[&str]| {
        let name = |id: &&str| match *id {
            "1" => Some("ada".to_owned()),
            "2" => Some("ben".to_owned()),
            _ => None,
        };
        Ok(ids.iter().map(name).collect())
    };
    let who = Who {
        account,
        accounts: &accounts,
    };
    app.run(|| Ok(answer(request, &who))).expect("an answer")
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
        let account = if path.starts_with(BENS) { "ben" } else { "ada" };
        ask(
            &mut self.app,
            account,
            (method, path),
            headers,
            body.as_bytes(),
        )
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
