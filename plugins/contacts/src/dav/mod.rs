mod books;
mod cards;
mod collections;
mod filters;
mod multistatus;
mod path;
mod propfind;
mod props;
mod refusal;
mod report;
mod rows;
mod xml;

use acloud::Result;
use acloud::http::Response;

use books::Library;
use refusal::{Answer, METHODS, Refusal};
use xml::tree::Element;

const XML: &str = "application/xml; charset=utf-8";
const LARGEST_QUESTION: usize = 1024 * 1024;

pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub is_too_large: bool,
}

type Accounts<'a> = dyn Fn(&[&str]) -> Result<Vec<Option<String>>> + 'a;

pub struct Who<'a> {
    pub account: &'a str,
    pub accounts: &'a Accounts<'a>,
}

struct Call<'a> {
    request: Request,
    who: &'a Who<'a>,
    parts: Vec<String>,
    base: String,
}

impl<'a> Call<'a> {
    fn new(request: Request, who: &'a Who<'a>) -> Answer<Self> {
        let mut parts = path::parts(&request.path).ok_or_else(Refusal::not_found)?;
        if parts.is_empty() || !parts[0].eq_ignore_ascii_case(who.account) {
            return Err(Refusal::not_found());
        }
        parts.remove(0);
        Ok(Self {
            base: path::home(who.account),
            who,
            request,
            parts,
        })
    }

    fn header(&self, name: &str) -> Option<&str> {
        let mut all = self.request.headers.iter();
        all.find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn wants_minimal(&self) -> bool {
        let is_brief = self
            .header("brief")
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("t"));
        let mut wishes = self.request.headers.iter();
        is_brief
            || wishes.any(|(name, value)| {
                name.eq_ignore_ascii_case("prefer")
                    && value
                        .split(',')
                        .any(|wish| wish.trim().eq_ignore_ascii_case("return=minimal"))
            })
    }

    fn body(&self, limit: usize) -> Answer<&str> {
        if self.request.is_too_large || self.request.body.len() > limit {
            return Err(Refusal::too_large(limit));
        }
        std::str::from_utf8(&self.request.body)
            .map_err(|_| Refusal::bad_request("The request body is not UTF-8"))
    }

    fn question(&self) -> Answer<Option<Element>> {
        xml::tree::parse(self.body(LARGEST_QUESTION)?)
    }

    fn place(&self) -> Vec<&str> {
        self.parts.iter().map(String::as_str).collect()
    }

    fn library(&self) -> Answer<Library> {
        Library::open(self.who)
    }

    fn prefix(&self, segment: &str) -> String {
        let mut prefix = self.base.clone();
        path::encode_segment(&mut prefix, segment);
        prefix.push('/');
        prefix
    }
}

fn plain(status: u16, headers: &[(&str, &str)]) -> Response {
    let mut response = Response::new(status, "text/plain; charset=utf-8", Vec::new());
    let headers = headers
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
    response.headers.extend(headers);
    response
}

fn handle(call: &Call<'_>) -> Answer<Response> {
    match call.request.method.as_str() {
        "OPTIONS" => Ok(plain(200, &[("allow", METHODS)])),
        "PROPFIND" => propfind::handle(call),
        "REPORT" => report::handle(call),
        "GET" => cards::get(call, false),
        "HEAD" => cards::get(call, true),
        "PUT" => cards::put(call),
        "DELETE" => cards::delete(call),
        "COPY" => cards::transfer(call, false),
        "MOVE" => cards::transfer(call, true),
        "MKCOL" => collections::make(call),
        "PROPPATCH" => collections::proppatch(call),
        other => Err(Refusal::not_allowed(format!(
            "The {other} method is not allowed here"
        ))),
    }
}

pub fn answer(request: Request, who: &Who<'_>) -> Response {
    let answered = Call::new(request, who).and_then(|call| handle(&call));
    answered.unwrap_or_else(Refusal::into_response)
}
