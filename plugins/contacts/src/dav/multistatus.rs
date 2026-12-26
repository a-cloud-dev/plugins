use acloud::blobs::{self, Upload};
use acloud::http::Response;

use super::large;
use super::props::{DAV, Known, Prop, props_of};
use super::refusal::{Answer, Refusal};
use super::xml::tree::Element;
use super::xml::write::escape_into;
use super::{Call, XML};

const OPENING: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:multistatus xmlns:d=\"DAV:\" xmlns:s=\"http://sabredav.org/ns\" xmlns:oc=\"http://owncloud.org/ns\" xmlns:card=\"urn:ietf:params:xml:ns:carddav\" xmlns:cs=\"http://calendarserver.org/ns/\">";
const FOUND: &str = "</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>";
const MISSING: &str = "</d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>";
const AT_ONCE: usize = 1024 * 1024;

pub trait Row {
    fn href(&self, out: &mut String);
    fn write(&self, prop: Known, out: &mut String) -> bool;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Every,
    Names,
    Chosen,
}

pub struct Plan {
    props: Vec<Prop>,
    shape: Shape,
    is_minimal: bool,
}

impl Plan {
    pub fn propfind(call: &Call, root: Option<&Element>, defaults: &[Known]) -> Answer<Self> {
        let is_minimal = call.wants_minimal();
        let every = |shape, props| Self {
            props,
            shape,
            is_minimal,
        };
        let defaults = || defaults.iter().copied().map(Prop::from).collect();
        let Some(root) = root else {
            return Ok(every(Shape::Every, defaults()));
        };
        if !root.is(DAV, "propfind") {
            return Err(Refusal::bad_request("Expected a DAV:propfind request"));
        }
        if let Some(prop) = root.child(DAV, "prop") {
            return Ok(every(Shape::Chosen, props_of(Some(prop))));
        }
        if root.child(DAV, "propname").is_some() {
            return Ok(every(Shape::Names, Prop::every()));
        }
        Ok(every(Shape::Every, defaults()))
    }

    pub fn report(call: &Call, props: Vec<Prop>, defaults: &[Known]) -> Self {
        let is_minimal = call.wants_minimal();
        if props.is_empty() {
            return Self {
                props: defaults.iter().copied().map(Prop::from).collect(),
                shape: Shape::Every,
                is_minimal,
            };
        }
        Self {
            props,
            shape: Shape::Chosen,
            is_minimal,
        }
    }

    pub fn wants(&self, known: Known) -> bool {
        self.props.iter().any(|prop| prop.known == Some(known))
    }
}

pub struct Multistatus<'a> {
    out: String,
    sent: Option<Upload>,
    plan: &'a Plan,
}

impl<'a> Multistatus<'a> {
    pub fn new(plan: &'a Plan) -> Self {
        Self {
            out: OPENING.to_owned(),
            sent: None,
            plan,
        }
    }

    pub fn flush(&mut self) -> Answer<()> {
        if self.out.len() < AT_ONCE {
            return Ok(());
        }
        let upload = match &mut self.sent {
            Some(upload) => upload,
            None => self
                .sent
                .insert(blobs::create("answer.xml", "application/xml")?),
        };
        upload.write(self.out.as_bytes())?;
        self.out.clear();
        Ok(())
    }

    pub fn push(&mut self, row: &impl Row) {
        self.out.push_str("<d:response><d:href>");
        row.href(&mut self.out);
        self.out.push_str("</d:href>");
        let missing = self.found(row);
        let is_quiet = self.plan.is_minimal || self.plan.shape != Shape::Chosen;
        if !missing.is_empty() && !is_quiet {
            self.out.push_str("<d:propstat><d:prop>");
            missing.iter().for_each(|prop| self.out.push_str(prop));
            self.out.push_str(MISSING);
        }
        self.out.push_str("</d:response>");
    }

    fn found(&mut self, row: &impl Row) -> Vec<&'a str> {
        let start = self.out.len();
        self.out.push_str("<d:propstat><d:prop>");
        let body = self.out.len();
        let mut missing = Vec::new();
        for prop in &self.plan.props {
            let mark = self.out.len();
            let is_there = prop
                .known
                .is_some_and(|known| row.write(known, &mut self.out));
            if !is_there {
                missing.push(prop.empty.as_str());
            } else if self.plan.shape == Shape::Names {
                self.out.truncate(mark);
                self.out.push_str(&prop.empty);
            }
        }
        if self.out.len() == body {
            self.out.truncate(start);
        } else {
            self.out.push_str(FOUND);
        }
        missing
    }

    pub fn missing(&mut self, href: &str) {
        self.status(href, "404 Not Found", "");
    }

    pub fn cut_short(&mut self, href: &str) {
        let reason = "<d:error><d:number-of-matches-within-limits/></d:error>";
        self.status(href, "507 Insufficient Storage", reason);
    }

    fn status(&mut self, href: &str, status: &str, reason: &str) {
        self.out.push_str("<d:response><d:href>");
        escape_into(&mut self.out, href);
        self.out.push_str("</d:href><d:status>HTTP/1.1 ");
        self.out.push_str(status);
        self.out.push_str("</d:status>");
        self.out.push_str(reason);
        self.out.push_str("</d:response>");
    }

    pub fn token(&mut self, token: &str) {
        super::xml::write::text_element(&mut self.out, "d:sync-token", token);
    }

    pub fn finish(mut self) -> Answer<Response> {
        self.out.push_str("</d:multistatus>");
        let mut response = match self.sent {
            Some(mut upload) => {
                upload.write(self.out.as_bytes())?;
                let blob = upload.finish()?;
                large::keep(&blob)?;
                Response {
                    status: 207,
                    ..Response::blob(blob.id, XML)
                }
            }
            None => Response::new(207, XML, self.out),
        };
        if self.plan.is_minimal && self.plan.shape != Shape::Names {
            let applied = ("preference-applied", "return=minimal");
            response
                .headers
                .push((applied.0.to_owned(), applied.1.to_owned()));
        }
        Ok(response)
    }
}
