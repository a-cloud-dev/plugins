use crate::error::{OfficeError, Result};
use crate::limits::Limits;
use crate::package::Package;
use crate::xml::{Element, escape_attr, parse_xml};

pub const REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
pub const OFFICE_DOCUMENT: &str = "officeDocument";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rel {
    pub id: String,
    pub kind: String,
    pub target: String,
    pub external: bool,
}

impl Rel {
    pub fn kind_is(&self, suffix: &str) -> bool {
        self.kind.rsplit('/').next() == Some(suffix)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Rels {
    pub items: Vec<Rel>,
    pub changed: bool,
}

pub fn rels_name(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((directory, file)) => format!("{directory}/_rels/{file}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

pub fn resolve_target(part: &str, target: &str) -> String {
    if let Some(absolute) = target.strip_prefix('/') {
        return normalize(absolute);
    }
    let base = part.rsplit_once('/').map_or("", |(directory, _)| directory);
    normalize(&format!("{base}/{target}"))
}

fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for piece in path.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

impl Rels {
    pub fn read(package: &mut Package, part: &str, limits: &Limits) -> Result<Self> {
        let name = rels_name(part);
        if !package.contains(&name) {
            return Ok(Self::default());
        }
        let root = parse_xml(&package.read_text(&name)?, limits)?;
        let items = root
            .elements()
            .filter(|element| element.local_name() == "Relationship")
            .map(|element| Rel {
                id: element.attr("Id").unwrap_or_default().to_owned(),
                kind: element.attr("Type").unwrap_or_default().to_owned(),
                target: element.attr("Target").unwrap_or_default().to_owned(),
                external: element.attr("TargetMode") == Some("External"),
            })
            .collect();
        Ok(Self {
            items,
            changed: false,
        })
    }

    pub fn find(&self, id: &str) -> Option<&Rel> {
        self.items.iter().find(|rel| rel.id == id)
    }

    pub fn first_of(&self, suffix: &str) -> Option<&Rel> {
        self.items.iter().find(|rel| rel.kind_is(suffix))
    }

    pub fn external_id(&mut self, target: &str, kind: &str) -> String {
        if let Some(found) = self
            .items
            .iter()
            .find(|rel| rel.external && rel.target == target && rel.kind_is("hyperlink"))
        {
            return found.id.clone();
        }
        self.add(kind, target, true)
    }

    pub fn internal_id(&mut self, kind: &str, target: &str) -> String {
        self.add(kind, target, false)
    }

    fn add(&mut self, kind: &str, target: &str, external: bool) -> String {
        let mut number = self.items.len() + 1;
        while self
            .items
            .iter()
            .any(|rel| rel.id == format!("rId{number}"))
        {
            number += 1;
        }
        let id = format!("rId{number}");
        self.items.push(Rel {
            id: id.clone(),
            kind: kind.to_owned(),
            target: target.to_owned(),
            external,
        });
        self.changed = true;
        id
    }

    pub fn to_xml(&self) -> String {
        let mut out = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"{REL_NS}\">"
        );
        for rel in &self.items {
            out.push_str("<Relationship Id=\"");
            escape_attr(&rel.id, &mut out);
            out.push_str("\" Type=\"");
            escape_attr(&rel.kind, &mut out);
            out.push_str("\" Target=\"");
            escape_attr(&rel.target, &mut out);
            out.push('"');
            if rel.external {
                out.push_str(" TargetMode=\"External\"");
            }
            out.push_str("/>");
        }
        out.push_str("</Relationships>");
        out
    }

    pub fn store(&self, package: &mut Package, part: &str) -> Result<()> {
        if self.changed {
            package.set(&rels_name(part), self.to_xml().into_bytes())?;
        }
        Ok(())
    }
}

pub fn main_part(package: &mut Package, limits: &Limits) -> Result<String> {
    let root: Element = parse_xml(&package.read_text("_rels/.rels")?, limits)?;
    root.elements()
        .find(|element| {
            element
                .attr("Type")
                .is_some_and(|kind| kind.ends_with(OFFICE_DOCUMENT))
        })
        .and_then(|element| element.attr("Target"))
        .map(|target| normalize(target.trim_start_matches('/')))
        .ok_or_else(|| OfficeError::Missing("main document part".into()))
}
