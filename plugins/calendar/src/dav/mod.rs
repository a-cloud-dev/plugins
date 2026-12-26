mod boxes;
mod collections;
mod filters;
mod multistatus;
mod objects;
mod outbox;
mod path;
mod propfind;
mod props;
mod refusal;
mod report;
mod rows;
mod xml;

use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;

use refusal::{Answer, METHODS, Refusal};
use xml::tree::Element;

use crate::store;

const XML: &str = "application/xml; charset=utf-8";
const LARGEST_QUESTION: usize = 1024 * 1024;

pub struct Call {
    request: Served,
    account: String,
    parts: Vec<String>,
    base: String,
}

impl Call {
    fn new(request: Served) -> Answer<Self> {
        let account = store::my_account()?.ok_or_else(Refusal::not_found)?;
        let mut parts = path::parts(&request.path).ok_or_else(Refusal::not_found)?;
        if parts.is_empty() || !parts[0].eq_ignore_ascii_case(&account) {
            return Err(Refusal::not_found());
        }
        parts.remove(0);
        Ok(Self {
            base: path::home(&account),
            account,
            request,
            parts,
        })
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.request.header(name)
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
        if self.request.upload.is_some() || self.request.body.len() > limit {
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

    fn prefix(&self, calendar: &str) -> String {
        let mut prefix = self.base.clone();
        path::encode_segment(&mut prefix, calendar);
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

fn answer(call: &Call) -> Answer<Response> {
    match call.request.method.as_str() {
        "OPTIONS" => Ok(plain(200, &[("allow", METHODS)])),
        "PROPFIND" => propfind::handle(call),
        "REPORT" => report::handle(call),
        "GET" => objects::get(call, false),
        "HEAD" => objects::get(call, true),
        "PUT" => objects::put(call),
        "DELETE" => objects::delete(call),
        "COPY" => objects::transfer(call, false),
        "MOVE" => objects::transfer(call, true),
        "POST" => outbox::post(call),
        "MKCALENDAR" => collections::make(call, false),
        "MKCOL" => collections::make(call, true),
        "PROPPATCH" => collections::proppatch(call),
        other => Err(Refusal::not_allowed(format!(
            "The {other} method is not allowed here"
        ))),
    }
}

#[acloud::serve]
fn serve(request: Served) -> Result<Response> {
    let answered = Call::new(request).and_then(|call| answer(&call));
    Ok(answered.unwrap_or_else(Refusal::into_response))
}
