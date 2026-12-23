use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::BufRead;

use quick_xml::events::BytesStart;

use super::parts::{Parts, Style};
use super::table::{Merge, Table};
use super::xml::{Step, is_on, local, stream, value};
use crate::lists::Lists;
use crate::markup::escape;

const SKIPPED: [&str; 8] = [
    "Fallback",
    "del",
    "moveFrom",
    "instrText",
    "rPrChange",
    "pPrChange",
    "sectPr",
    "tabs",
];
const DEEPEST: u8 = 8;
const MOST_WRITTEN: usize = 400 * 1024;
const UNITS: u32 = 12_700;
const MOST_WIDTH: usize = 63;
const MOST_QUOTE: usize = 1600;

#[derive(Default)]
struct Run {
    is_open: bool,
    marks: Vec<&'static str>,
}

#[derive(Default)]
struct Paragraph {
    text: String,
    plain: String,
    style: Style,
    number: Option<String>,
    level: Option<u8>,
    inner: usize,
}

struct Body<'a> {
    parts: &'a Parts,
    skips: usize,
    pages: Vec<Lists>,
    tables: Vec<Table>,
    paragraph: Option<Paragraph>,
    run: Run,
    is_text: bool,
    links: Vec<bool>,
    alt: String,
    width: u32,
    has_contents: bool,
    notes: Vec<String>,
    quoted: Vec<String>,
    quotes: BTreeMap<String, String>,
    written: &'a Cell<usize>,
}

pub struct Written {
    pub html: String,
    pub notes: Vec<String>,
    pub quotes: BTreeMap<String, String>,
    pub is_too_long: bool,
}

pub fn write(source: impl BufRead, parts: &Parts) -> Written {
    let length = Cell::new(0);
    let mut body = Body {
        parts,
        skips: 0,
        pages: vec![Lists::default()],
        tables: Vec::new(),
        paragraph: None,
        run: Run::default(),
        is_text: false,
        links: Vec::new(),
        alt: String::new(),
        width: 0,
        has_contents: false,
        notes: Vec::new(),
        quoted: Vec::new(),
        quotes: BTreeMap::new(),
        written: &length,
    };
    stream(
        source,
        |step| body.take(step),
        || length.get() <= MOST_WRITTEN,
    );
    while body.pages.len() > 1 {
        body.cell_ends();
        body.table_ends();
    }
    let page = body.pages.pop().unwrap_or_default();
    Written {
        html: page.finish(),
        notes: body.notes,
        quotes: body.quotes,
        is_too_long: length.get() > MOST_WRITTEN,
    }
}

impl Body<'_> {
    fn take(&mut self, step: Step) {
        match step {
            Step::Opens(tag) => {
                let name = tag.name();
                let name = local(name.as_ref());
                if self.skips > 0 || SKIPPED.contains(&name) {
                    self.skips += 1;
                    return;
                }
                self.opens(name, tag);
            }
            Step::Closes(_) if self.skips > 0 => self.skips -= 1,
            Step::Closes(name) => self.closes(name),
            Step::Says(text) if self.is_text && self.skips == 0 => self.says(text),
            Step::Says(_) => {}
        }
    }

    fn opens(&mut self, name: &str, tag: &BytesStart) {
        match name {
            "p" => match &mut self.paragraph {
                Some(paragraph) => paragraph.inner += 1,
                None => self.paragraph = Some(Paragraph::default()),
            },
            "pStyle" | "ilvl" | "numId" => self.shaped(name, &value(tag, "val")),
            "r" => {
                self.run = Run {
                    is_open: true,
                    marks: Vec::new(),
                }
            }
            "b" | "i" | "u" | "strike" | "vertAlign" | "position" if self.run.is_open => {
                self.marked(name, tag)
            }
            "t" => self.is_text = true,
            "tab" if self.run.is_open => self.says(" "),
            "noBreakHyphen" => self.says("-"),
            "br" | "cr" if value(tag, "type").is_none() => {
                self.adds("<br>");
                self.says_plain("\n");
            }
            "hyperlink" => self.link(tag),
            "extent" => {
                let width = value(tag, "cx").and_then(|width| width.parse::<u32>().ok());
                self.width = width.unwrap_or(0) / UNITS;
            }
            "docPr" => self.alt = value(tag, "descr").unwrap_or_default(),
            "blip" => self.picture(tag),
            "commentRangeStart" => self.quoted.extend(value(tag, "id")),
            "commentRangeEnd" => {
                let id = value(tag, "id").unwrap_or_default();
                self.quoted.retain(|one| *one != id);
            }
            "footnoteReference" | "endnoteReference" => {
                let kind = name.trim_end_matches("Reference");
                let id = value(tag, "id").unwrap_or_default();
                self.notes.push(format!("{kind}:{id}"));
                self.adds(&format!("<sup>{}</sup>", self.notes.len()));
            }
            "tbl" | "tr" | "tc" | "gridSpan" | "vMerge" | "tblHeader" => self.table(name, tag),
            _ => {}
        }
    }

    fn closes(&mut self, name: &str) {
        match name {
            "p" => self.paragraph_ends(),
            "r" => self.run.is_open = false,
            "t" => self.is_text = false,
            "hyperlink" if self.links.pop() == Some(true) => self.adds("</a>"),
            "tc" if self.pages.len() > 1 => self.cell_ends(),
            "tbl" => self.table_ends(),
            _ => {}
        }
    }

    fn adds(&mut self, text: &str) {
        if let Some(paragraph) = &mut self.paragraph {
            paragraph.text.push_str(text);
        }
    }

    fn says_plain(&mut self, text: &str) {
        if let Some(paragraph) = &mut self.paragraph {
            paragraph.plain.push_str(text);
        }
    }

    fn says(&mut self, text: &str) {
        self.written.set(self.written.get() + text.len());
        for id in &self.quoted {
            let quote = self.quotes.entry(id.clone()).or_default();
            if quote.len() < MOST_QUOTE {
                quote.push_str(text);
            }
        }
        self.says_plain(text);
        let mut out = escape(text);
        for mark in &self.run.marks {
            out = format!("<{mark}>{out}</{mark}>");
        }
        self.adds(&out);
    }

    fn shaped(&mut self, name: &str, told: &Option<String>) {
        let told = told.clone().unwrap_or_default();
        let known = self.parts.styles.get(&told).cloned();
        let Some(paragraph) = &mut self.paragraph else {
            return;
        };
        if paragraph.inner > 0 {
            return;
        }
        match name {
            "pStyle" => paragraph.style = known.unwrap_or_default(),
            "numId" => paragraph.number = Some(told),
            _ => paragraph.level = told.parse().ok(),
        }
    }

    fn marked(&mut self, name: &str, tag: &BytesStart) {
        let mark = match (name, value(tag, "val").as_deref()) {
            _ if !is_on(tag) => return,
            ("b", _) => "strong",
            ("i", _) => "em",
            ("u", _) => "u",
            ("strike", _) => "s",
            ("position", Some(height)) if height.starts_with('-') => "sub",
            ("position", Some(_)) => "sup",
            (_, Some("superscript")) => "sup",
            (_, Some("subscript")) => "sub",
            _ => return,
        };
        self.run.marks.push(mark);
    }

    fn link(&mut self, tag: &BytesStart) {
        let id = value(tag, "id").unwrap_or_default();
        let target = self.parts.targets.get(&id).filter(|target| target.is_far);
        let start = target.map(|target| format!("<a href=\"{}\">", escape(&target.address)));
        self.links.push(start.is_some());
        self.adds(&start.unwrap_or_default());
    }

    fn picture(&mut self, tag: &BytesStart) {
        let id = value(tag, "embed").unwrap_or_default();
        let alt = std::mem::take(&mut self.alt);
        let width = std::mem::take(&mut self.width);
        if let Some(target) = self.parts.targets.get(&id).filter(|target| !target.is_far) {
            let (source, alt) = (escape(&target.address), escape(&alt));
            self.adds(&format!(
                "<img src=\"{source}\" alt=\"{alt}\" width=\"{width}\">"
            ));
        }
    }

    fn paragraph_ends(&mut self) {
        match &mut self.paragraph {
            Some(paragraph) if paragraph.inner > 0 => {
                paragraph.inner -= 1;
                paragraph.text.push(' ');
                return;
            }
            _ => {}
        }
        if let (Some(paragraph), Some(page)) = (self.paragraph.take(), self.pages.last_mut()) {
            if paragraph.style.is_contents {
                if !std::mem::replace(&mut self.has_contents, true) {
                    page.block("<div class=\"toc-macro\"></div>");
                }
                return;
            }
            place(paragraph, page, self.parts);
        }
    }

    fn table(&mut self, name: &str, tag: &BytesStart) {
        if name == "tbl" {
            self.tables.push(Table::default());
            return;
        }
        let Some(table) = self.tables.last_mut() else {
            return;
        };
        match name {
            "tr" => table.row(),
            "tblHeader" if is_on(tag) => table.is_head(),
            "tc" => {
                table.cell();
                self.pages.push(Lists::default());
            }
            "gridSpan" => {
                let width = value(tag, "val").and_then(|width| width.parse().ok());
                if let Some(cell) = table.last() {
                    cell.width = width.unwrap_or(1).clamp(1, MOST_WIDTH);
                }
            }
            "vMerge" => {
                let starts = value(tag, "val").as_deref() == Some("restart");
                if let Some(cell) = table.last() {
                    cell.merge = if starts { Merge::Starts } else { Merge::GoesOn };
                }
            }
            _ => {}
        }
    }

    fn cell_ends(&mut self) {
        let inside = self.pages.pop().map(Lists::finish);
        if let Some(cell) = self.tables.last_mut().and_then(Table::last) {
            cell.inside = inside.unwrap_or_default();
        }
    }

    fn table_ends(&mut self) {
        if let (Some(table), Some(page)) = (self.tables.pop(), self.pages.last_mut()) {
            page.block(&table.finish());
        }
    }
}

fn place(paragraph: Paragraph, page: &mut Lists, parts: &Parts) {
    let Paragraph {
        text,
        plain,
        style,
        number,
        level,
        ..
    } = paragraph;
    if text.trim().is_empty() {
        return;
    }
    if style.is_code {
        let line = escape(&plain);
        match page.out.strip_suffix("</pre>") {
            Some(before) => page.out = format!("{before}\n{line}</pre>"),
            None => page.block(&format!("<pre>{line}</pre>")),
        }
        return;
    }
    if let Some(level) = style.level {
        let text = text.replace("<strong>", "").replace("</strong>", "");
        page.block(&format!("<h{0}>{text}</h{0}>", level.min(6)));
        return;
    }
    let known = style.list.unwrap_or_default();
    let level = level.unwrap_or(known.1).min(DEEPEST);
    let number = number.unwrap_or(known.0);
    match Some(number).filter(|number| !number.is_empty() && number != "0") {
        Some(number) => {
            let is_numbered = parts.numbered.get(&(number, level)) == Some(&true);
            page.item(usize::from(level), is_numbered, false, &text);
        }
        None => page.block(&format!("<p>{text}</p>")),
    }
}
