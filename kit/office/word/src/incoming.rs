use std::sync::Arc;

use wordcraft_engine::doc::props::{Rgb, TabAlign, TabLeader, TabStop};
use wordcraft_engine::doc::{Block, Blocks, Document, Paragraph};

use crate::framed::{find, group, readable};
use crate::looks::Look;

const MARK: &str = "officetold7f3a";
const LOOK: &str = "officelook7f3a";
const QUIET: &[&str] = &[
    "stylesheet",
    "fonttbl",
    "info",
    "pict",
    "xe",
    "tc",
    "fldrslt",
    "object",
    "listtext",
    "pntext",
];
const OWN: &[&str] = &[
    "header", "headerl", "headerr", "headerf", "footer", "footerl", "footerr", "footerf",
    "footnote", "shptxt",
];
const SEEN: &[&str] = &[
    "u",
    "tab",
    "emdash",
    "endash",
    "bullet",
    "lquote",
    "rquote",
    "ldblquote",
    "rdblquote",
    "line",
];
const PLAIN: &[u8] = b"\\b0\\i0\\fs3 ";
const NAMES: &[&[u8]] = &[b"heading ", b"title;", b"quote;"];
const ENDS: &[&str] = &["par", "cell", "nestcell", "sect"];

#[derive(Clone, Default, PartialEq)]
struct Told {
    tabs: Vec<TabStop>,
    align: TabAlign,
    leader: TabLeader,
    next: bool,
    whole: bool,
    shade: Option<usize>,
}

pub(crate) struct Incoming {
    pub(crate) bytes: Vec<u8>,
    told: Vec<Told>,
    looks: Vec<Look>,
    colours: Vec<Option<Rgb>>,
}

#[derive(Clone, Default)]
struct State {
    told: Told,
    look: Look,
    said: Look,
    quiet: bool,
    own: bool,
}

fn word(text: &[u8], at: usize) -> (&str, Option<i32>, usize) {
    let rest = text.get(at + 1..).unwrap_or_default();
    let long = rest.iter().take_while(|one| one.is_ascii_alphabetic());
    let long = long.count();
    if long == 0 {
        return ("", None, 2);
    }
    let (name, rest) = rest.split_at(long);
    let digits = rest
        .iter()
        .enumerate()
        .take_while(|(at, one)| one.is_ascii_digit() || (*at == 0 && **one == b'-'));
    let digits = rest.get(..digits.count()).unwrap_or_default();
    let number = std::str::from_utf8(digits).ok();
    let number = number.and_then(|digits| digits.parse().ok());
    let name = std::str::from_utf8(name).unwrap_or_default();
    let space = rest.get(digits.len()) == Some(&b' ');
    (name, number, 1 + long + digits.len() + usize::from(space))
}

impl Told {
    fn hear(&mut self, name: &str, number: Option<i32>) {
        match name {
            "pard" => *self = Told::default(),
            "tqc" => self.align = TabAlign::Center,
            "tqr" => self.align = TabAlign::Right,
            "tqdec" => self.align = TabAlign::Decimal,
            "tldot" => self.leader = TabLeader::Dot,
            "tlmdot" => self.leader = TabLeader::MiddleDot,
            "tlhyph" => self.leader = TabLeader::Hyphen,
            "tlul" | "tlth" => self.leader = TabLeader::Underscore,
            "tx" | "t" => {
                let bar = name == "t";
                self.tabs.push(TabStop {
                    pos: number.unwrap_or_default() as f32 / 20.0,
                    align: if bar { TabAlign::Bar } else { self.align },
                    leader: self.leader,
                });
                self.align = TabAlign::default();
                self.leader = TabLeader::default();
            }
            "keepn" => self.next = number != Some(0),
            "keep" => self.whole = number != Some(0),
            "cbpat" => self.shade = number.and_then(|at| usize::try_from(at).ok()),
            _ => (),
        }
    }

    fn give(&self, paragraph: &mut Paragraph, colours: &[Option<Rgb>]) {
        let props = &mut paragraph.props;
        if !self.tabs.is_empty() {
            props.tabs = Some(self.tabs.clone());
        }
        if self.next {
            props.keep_next = Some(true);
        }
        if self.whole {
            props.keep_lines = Some(true);
        }
        if let Some(shade) = self.shade.and_then(|at| *colours.get(at)?) {
            props.shading = Some(shade);
        }
    }
}

fn colours(text: &[u8]) -> Option<Vec<Option<Rgb>>> {
    let table = group(text, find(text, 0, b"{\\colortbl")?)?;
    let entries = table.get(10..table.len().checked_sub(1)?)?;
    let one = |entry: &[u8]| {
        let mut parts = [None; 3];
        let mut at = 0;
        while at < entry.len() {
            if entry.get(at) != Some(&b'\\') {
                at += 1;
                continue;
            }
            let (name, number, long) = word(entry, at);
            let value = number.and_then(|value| u8::try_from(value).ok());
            match name {
                "red" => parts[0] = value,
                "green" => parts[1] = value,
                "blue" => parts[2] = value,
                _ => (),
            }
            at += long;
        }
        Some(Rgb(parts[0]?, parts[1]?, parts[2]?))
    };
    Some(entries.split(|byte| *byte == b';').map(one).collect())
}

fn unstyled(text: &[u8]) -> Option<Vec<u8>> {
    let from = find(text, 0, b"{\\stylesheet")?;
    let sheet = group(text, from)?;
    let mut out = text.get(..from)?.to_vec();
    let mut copied = 0;
    let mut at = 1;
    while at < sheet.len() {
        if sheet.get(at) != Some(&b'{') {
            at += 1;
            continue;
        }
        let entry = group(sheet, at)?;
        let low = entry.to_ascii_lowercase();
        let name = NAMES.iter().find_map(|name| find(&low, 0, name));
        if let Some(name) = name {
            out.extend(sheet.get(copied..at + name)?);
            out.extend(PLAIN);
            copied = at + name;
        }
        at += entry.len();
    }
    out.extend(sheet.get(copied..)?);
    out.extend(text.get(from + sheet.len()..)?);
    Some(out)
}

pub(crate) fn incoming(text: &[u8]) -> Option<Incoming> {
    if !readable(text) {
        return None;
    }
    let plain = unstyled(text);
    let text = plain.as_deref().unwrap_or(text);
    let mut reading = Reading::default();
    let mut at = 0;
    while at < text.len() {
        at += reading.step(text, at)?;
    }
    Some(Incoming {
        bytes: reading.out,
        told: reading.told,
        looks: reading.looks,
        colours: colours(text).unwrap_or_default(),
    })
}

#[derive(Default)]
struct Reading {
    out: Vec<u8>,
    told: Vec<Told>,
    looks: Vec<Look>,
    outer: Vec<State>,
    now: State,
}

impl Reading {
    fn step(&mut self, text: &[u8], at: usize) -> Option<usize> {
        let mut long = 1;
        match text.get(at)? {
            b'{' => {
                self.outer.push(self.now.clone());
                self.now.own = false;
            }
            b'}' => {
                let mut outer = self.outer.pop().unwrap_or_default();
                if !self.now.own {
                    outer.said = self.now.said.clone();
                }
                self.now = outer;
            }
            b'\\' => {
                let (name, number, length) = word(text, at);
                long = length.min(text.len() - at);
                let sign = text.get(at + 1);
                if sign == Some(&b'*') {
                    self.now.quiet = true;
                } else if name.is_empty() || SEEN.contains(&name) {
                    self.look();
                }
                if !self.now.quiet && Look::hides(name) {
                    self.now.look.hear(name, number);
                    self.out.extend(b"\\v0 ");
                    return Some(long);
                }
                self.hear(name, number);
            }
            b'\r' | b'\n' => (),
            _ => self.look(),
        }
        self.out.extend(text.get(at..at + long)?);
        Some(long)
    }

    fn hear(&mut self, name: &str, number: Option<i32>) {
        self.now.told.hear(name, number);
        self.now.look.hear(name, number);
        if QUIET.contains(&name) {
            self.now.quiet = true;
        }
        if OWN.contains(&name) {
            self.now.quiet = false;
            self.now.own = true;
            self.now.said = Look::default();
        }
        if ENDS.contains(&name) {
            if self.now.told != Told::default() {
                let mark = format!("{{{MARK}{}.}}", self.told.len());
                self.out.extend(mark.bytes());
                self.told.push(self.now.told.clone());
            }
            self.now.said = Look::default();
        }
    }

    fn look(&mut self) {
        if self.now.quiet || self.now.look == self.now.said {
            return;
        }
        let mark = format!("{{{LOOK}{}.}}", self.looks.len());
        self.out.extend(mark.bytes());
        self.looks.push(self.now.look.clone());
        self.now.said = self.now.look.clone();
    }
}

fn taken(paragraph: &mut Paragraph, name: &str) -> Option<(usize, usize)> {
    let from = paragraph.text.find(name)?;
    let rest = paragraph.text.get(from + name.len()..)?;
    let digits = rest.split('.').next()?;
    let index = digits.parse().ok()?;
    let to = from + name.len() + digits.len() + 1;
    paragraph.delete(from, to.min(paragraph.text.len())).ok()?;
    Some((from, index))
}

impl Incoming {
    fn paragraph(&self, paragraph: &mut Paragraph) {
        while let Some((_, index)) = taken(paragraph, MARK) {
            if let Some(told) = self.told.get(index) {
                told.give(paragraph, &self.colours);
            }
        }
        while let Some((from, index)) = taken(paragraph, LOOK) {
            let to = paragraph.text.find(LOOK).unwrap_or(paragraph.text.len());
            let Some(look) = self.looks.get(index).filter(|_| from < to) else {
                continue;
            };
            let _ = paragraph.format(from, to, &|props| look.give(props, &self.colours));
        }
    }

    fn blocks(&self, blocks: &mut Blocks) {
        for block in blocks {
            match Arc::make_mut(block) {
                Block::Para(paragraph) => self.paragraph(paragraph),
                Block::Table(table) => {
                    let cells = table.rows.iter_mut().flat_map(|row| &mut row.cells);
                    cells.for_each(|cell| self.blocks(&mut cell.blocks));
                }
            }
        }
    }

    pub(crate) fn put_back(&self, document: &mut Document) {
        self.blocks(&mut document.body);
        for part in document.parts.values_mut() {
            self.blocks(&mut part.blocks);
        }
    }
}
