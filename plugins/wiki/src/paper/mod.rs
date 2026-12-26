mod frame;
mod run;
mod table;

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::attachments;
use crate::document::children;
use crate::markup::code_of;
use crate::tables::Attachment;
use crate::transfer::Pack;
use run::run;

const MOST_PICTURES: u64 = 24 * 1024 * 1024;
const FIRST_LINK: usize = 3;
const KIND: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

pub struct Paper {
    pack: Pack,
    body: String,
    links: Vec<String>,
    held: Vec<Attachment>,
    left: u64,
    pictures: usize,
    marks: usize,
    contents: Vec<(u64, String)>,
    first_mark: usize,
    lists: usize,
    is_counting: bool,
    is_book: bool,
}

fn words(node: &Value) -> String {
    let attrs = &node["attrs"];
    let own = ["label", "date", "text"]
        .iter()
        .find_map(|name| attrs[*name].as_str());
    let own = node["text"].as_str().or(own).unwrap_or_default();
    own.to_owned() + &children(node).iter().map(words).collect::<String>()
}

fn headings(node: &Value, into: &mut Vec<(u64, String)>) {
    for child in children(node) {
        if child["type"] == "heading" {
            into.push((level_of(child), words(child)));
        } else {
            headings(child, into);
        }
    }
}

fn level_of(node: &Value) -> u64 {
    node["attrs"]["level"].as_u64().unwrap_or(1).clamp(1, 5)
}

fn paragraph(shape: &str, inside: &str) -> String {
    format!("<w:p><w:pPr>{shape}</w:pPr>{inside}</w:p>")
}

fn styled(style: &str, inside: &str) -> String {
    paragraph(&format!("<w:pStyle w:val=\"{style}\"/>"), inside)
}

fn entry(level: u64, mark: usize, title: &str) -> String {
    let link = format!(
        "<w:hyperlink w:anchor=\"m{mark}\">{}</w:hyperlink>",
        run("", title)
    );
    styled(&format!("TOC{level}"), &link)
}

fn shape_of(node: &Value) -> String {
    let attrs = &node["attrs"];
    let mut shape = String::new();
    if let Some(steps) = attrs["indent"].as_u64().filter(|steps| *steps > 0) {
        shape.push_str(&format!("<w:ind w:left=\"{}\"/>", 360 * steps.min(12)));
    }
    let side = match attrs["align"].as_str() {
        Some("center") => "center",
        Some("right") => "right",
        Some("justify") => "both",
        _ => return shape,
    };
    shape + &format!("<w:jc w:val=\"{side}\"/>")
}

impl Paper {
    pub fn new(name: &str, titles: &[&str]) -> Result<Self> {
        let is_book = titles.len() > 1;
        let list = titles.iter().enumerate();
        let body = if is_book {
            list.map(|(at, title)| entry(1, at + 1, title)).collect()
        } else {
            String::new()
        };
        Ok(Self {
            pack: Pack::named(name, KIND)?,
            body,
            links: Vec::new(),
            held: Vec::new(),
            left: MOST_PICTURES,
            pictures: 0,
            marks: titles.len(),
            contents: Vec::new(),
            first_mark: 0,
            lists: 0,
            is_counting: false,
            is_book,
        })
    }

    fn relate(&mut self, kind: &str, target: &str, is_far: bool) -> usize {
        let id = self.links.len() + FIRST_LINK;
        self.links.push(frame::link(id, kind, target, is_far));
        id
    }

    fn marked(&self, mark: usize, inside: &str) -> String {
        format!(
            "<w:bookmarkStart w:id=\"{mark}\" w:name=\"m{mark}\"/>{inside}<w:bookmarkEnd w:id=\"{mark}\"/>"
        )
    }

    pub fn add(&mut self, at: usize, page: Id, title: &str, doc: &Value) -> Result<()> {
        self.held = attachments::of(page)?;
        let doc = &crate::embed::newest(&self.held, doc.clone());
        self.contents.clear();
        headings(doc, &mut self.contents);
        self.first_mark = self.marks + 1;
        let title = self.marked(at + 1, &run("", title));
        let head = if self.is_book {
            paragraph("<w:pStyle w:val=\"Heading1\"/><w:pageBreakBefore/>", &title)
        } else {
            styled("Title", &title)
        };
        self.body.push_str(&head);
        let text = self.blocks(doc);
        self.body.push_str(&text);
        Ok(())
    }

    fn blocks(&mut self, node: &Value) -> String {
        self.is_counting = false;
        let text = children(node)
            .iter()
            .map(|child| self.block(child))
            .collect();
        self.is_counting = false;
        text
    }

    fn item(&mut self, node: &Value) -> String {
        let list = &node["attrs"]["list"];
        let level = list["level"].as_u64().unwrap_or(0).min(8);
        let inside = self.inside(node);
        let tick = match list["text"].as_str() {
            Some("☐") => "☐ ",
            Some("☑" | "☒") => "☑ ",
            _ => "",
        };
        if !tick.is_empty() {
            let shape = format!(
                "<w:ind w:left=\"{}\" w:hanging=\"300\"/>",
                360 * (level + 1)
            );
            return paragraph(&shape, &(run("", tick) + &inside));
        }
        let is_ordered = list["kind"] == "ordered";
        if is_ordered && !self.is_counting {
            self.lists += 1;
        }
        self.is_counting = is_ordered || (self.is_counting && level > 0);
        let number = if is_ordered { self.lists + 1 } else { 1 };
        let shape = format!(
            "<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{number}\"/></w:numPr><w:spacing w:after=\"40\"/>"
        );
        paragraph(&shape, &inside)
    }

    fn block(&mut self, node: &Value) -> String {
        let kind = node["type"].as_str().unwrap_or_default();
        if kind == "paragraph" && node["attrs"]["list"].is_object() {
            return self.item(node);
        }
        self.is_counting = false;
        match kind {
            "heading" => {
                self.marks += 1;
                let mark = self.marks;
                let inside = self.inside(node);
                let level = level_of(node) + u64::from(self.is_book);
                styled(&format!("Heading{level}"), &self.marked(mark, &inside))
            }
            "codeBlock" => {
                let lines: String = code_of(node)
                    .split('\n')
                    .map(|line| styled("SourceCode", &run("", &line.replace('\t', "    "))))
                    .collect();
                lines + "<w:p/>"
            }
            "panel" => self.panel(node),
            "expand" => self.blocks(node),
            "expandTitle" => {
                let inside = run("<w:b/>", &words(node));
                paragraph("<w:keepNext/>", &inside)
            }
            "table" => self.table(node),
            "pageBreak" => "<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>".to_owned(),
            "toc" => (self.first_mark..)
                .zip(&self.contents)
                .map(|(mark, (level, title))| entry(*level, mark, title))
                .collect(),
            "appBlock" => String::new(),
            "image" => {
                let picture = self.inline(node);
                paragraph("", &picture)
            }
            _ => {
                let inside = self.inside(node);
                paragraph(&shape_of(node), &inside)
            }
        }
    }

    pub fn finish(mut self, title: &str, language: &str) -> Result<Blob> {
        self.pack.text("[Content_Types].xml", &frame::types())?;
        self.pack.text("_rels/.rels", &frame::package_links())?;
        self.pack.text("docProps/core.xml", &frame::core(title))?;
        self.pack
            .text("word/document.xml", &frame::document(&self.body))?;
        self.pack
            .text("word/styles.xml", &frame::styles(language))?;
        self.pack
            .text("word/numbering.xml", &frame::numbering(self.lists))?;
        let links = frame::document_links(&self.links);
        self.pack.text("word/_rels/document.xml.rels", &links)?;
        self.pack.close()
    }
}
