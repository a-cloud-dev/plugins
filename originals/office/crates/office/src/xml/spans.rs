use quick_xml::events::Event;
use quick_xml::reader::Reader;

use super::dom::{local, xml_error};
use crate::error::{OfficeError, Result};

#[derive(Clone, Debug)]
pub struct Span {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug)]
pub struct Container {
    pub content_start: usize,
    pub content_end: usize,
    pub children: Vec<Span>,
}

impl Span {
    pub fn slice<'a>(&self, xml: &'a str) -> &'a str {
        &xml[self.start..self.end]
    }
}

pub fn container(xml: &str, path: &[&str]) -> Result<Container> {
    let mut reader = Reader::from_str(xml);
    let mut depth = 0usize;
    let mut matched = 0usize;
    let mut found: Option<Container> = None;
    let mut child_start = 0usize;
    loop {
        let before = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(xml_error)?;
        let after = reader.buffer_position() as usize;
        match event {
            Event::Start(start) => {
                let name = start.name().as_ref().to_owned();
                if found.is_some() && depth == path.len() {
                    child_start = before;
                } else if found.is_none()
                    && depth == matched
                    && path.get(matched) == Some(&local(&name))
                {
                    matched += 1;
                    if matched == path.len() {
                        found = Some(open_container(name, before, after));
                    }
                }
                depth += 1;
            }
            Event::Empty(start) => {
                let name = start.name().as_ref().to_owned();
                if let Some(empty) =
                    empty_container(&mut found, depth, path, matched, name, before, after)
                {
                    return Ok(empty);
                }
            }
            Event::End(end) => {
                depth -= 1;
                let name = end.name().as_ref().to_owned();
                if finish_container(
                    &mut found,
                    depth,
                    path.len(),
                    name,
                    child_start,
                    before,
                    after,
                ) {
                    return found.ok_or_else(|| xml_error("lost container"));
                }
                if found.is_none() && depth < matched {
                    matched = depth;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Err(OfficeError::Missing(path.join("/")))
}

fn open_container(_name: String, _before: usize, after: usize) -> Container {
    Container {
        content_start: after,
        content_end: after,
        children: Vec::new(),
    }
}

fn finish_container(
    found: &mut Option<Container>,
    depth: usize,
    path_len: usize,
    name: String,
    child_start: usize,
    before: usize,
    after: usize,
) -> bool {
    if let Some(open) = found.as_mut() {
        if depth == path_len {
            open.children.push(Span {
                name,
                start: child_start,
                end: after,
            });
        } else if depth + 1 == path_len {
            open.content_end = before;
            return true;
        }
    }
    false
}

fn empty_container(
    found: &mut Option<Container>,
    depth: usize,
    path: &[&str],
    matched: usize,
    name: String,
    before: usize,
    after: usize,
) -> Option<Container> {
    if let Some(open) = found.as_mut().filter(|_| depth == path.len()) {
        open.children.push(Span {
            name,
            start: before,
            end: after,
        });
    } else if found.is_none()
        && depth == matched
        && path.get(matched) == Some(&local(&name))
        && matched + 1 == path.len()
    {
        return Some(Container {
            content_start: after,
            content_end: after,
            children: Vec::new(),
        });
    }
    None
}
