use std::fmt::Write as _;
use std::sync::Arc;

use wordcraft_engine::doc::props::{CharProps, LineSpacing, Rgb, TabAlign, TabLeader, TabStop};
use wordcraft_engine::doc::resolve::ResolvedPara;
use wordcraft_engine::doc::styles::TableStyleProps;
use wordcraft_engine::doc::{Block, Blocks, Document, InlineObject, Paragraph};

use crate::looks::{Look, look_marks};

const MARK: &str = "officemeasure7f3a";
const BEGINS: &str = "officebegins7f3a";
const ENDS: &str = "officeends7f3a";
const COLOURS: &str = "{\\colortbl;";

pub(crate) struct Measures {
    pub(crate) document: Document,
    held: Vec<ResolvedPara>,
    looks: Vec<Look>,
}

struct Palette {
    colours: Vec<Rgb>,
    first: usize,
}

impl Palette {
    fn entry(&mut self, colour: Rgb) -> usize {
        let held = self.colours.iter().position(|one| *one == colour);
        self.first
            + held.unwrap_or_else(|| {
                self.colours.push(colour);
                self.colours.len() - 1
            })
    }
}

pub(crate) fn told(result: String) -> InlineObject {
    InlineObject::Field {
        instr: "QUOTE".into(),
        result,
        locked: false,
        dirty: false,
        code: false,
        form: String::new(),
    }
}

fn twips(points: f32) -> i32 {
    (points * 20.0).round() as i32
}

fn tab(stop: &TabStop) -> String {
    let kind = match stop.align {
        TabAlign::Center => "\\tqc",
        TabAlign::Right => "\\tqr",
        TabAlign::Decimal => "\\tqdec",
        TabAlign::Bar => return format!("\\tb{}", twips(stop.pos)),
        TabAlign::Clear => return String::new(),
        TabAlign::Left => "",
    };
    let leader = match stop.leader {
        TabLeader::None => "",
        TabLeader::Dot => "\\tldot",
        TabLeader::Hyphen => "\\tlhyph",
        TabLeader::Underscore => "\\tlul",
        TabLeader::MiddleDot => "\\tlmdot",
    };
    format!("{kind}{leader}\\tx{}", twips(stop.pos))
}

fn words(held: &ResolvedPara, palette: &mut Palette) -> String {
    let mut out = String::from("\\b0\\i0");
    let line = match held.line_spacing {
        LineSpacing::Multiple(times) => ((times * 240.0).round() as i32, 1),
        LineSpacing::AtLeast(points) => (twips(points), 0),
        LineSpacing::Exactly(points) => (-twips(points), 0),
    };
    let _ = write!(
        out,
        "\\sb{}\\sa{}\\sl{}\\slmult{}",
        twips(held.space_before),
        twips(held.space_after),
        line.0,
        line.1
    );
    if held.numbering.is_none() {
        let _ = write!(
            out,
            "\\li{}\\ri{}\\fi{}",
            twips(held.indent_left),
            twips(held.indent_right),
            twips(held.indent_first)
        );
    }
    let said = [
        (held.before_auto, "\\sbauto1"),
        (held.after_auto, "\\saauto1"),
        (held.contextual_spacing, "\\contextualspace"),
        (held.keep_next, "\\keepn"),
        (held.keep_lines, "\\keep"),
        (held.widow_control, "\\widctlpar"),
    ];
    said.iter()
        .filter(|(on, _)| *on)
        .for_each(|(_, word)| out.push_str(word));
    held.tabs.iter().for_each(|stop| out.push_str(&tab(stop)));
    if let Some(shade) = held.shading {
        let _ = write!(out, "\\cbpat{}", palette.entry(shade));
    }
    out.push(' ');
    out
}

impl Measures {
    fn mark(&mut self, document: &Document, blocks: &mut Blocks, table: Option<&TableStyleProps>) {
        let styles = &document.styles;
        for block in blocks {
            match Arc::make_mut(block) {
                Block::Para(paragraph) => {
                    let para = table.map(|table| &table.para);
                    let found = styles.resolve_para_in(&paragraph.props, para);
                    let style = paragraph.props.style.clone();
                    let chr = table.map(|table| &table.chr);
                    let look = |props: &CharProps| {
                        Look::from(&styles.resolve_char_in(style.as_deref(), chr, props))
                    };
                    look_marks(paragraph, (BEGINS, ENDS), &look, &mut self.looks);
                    if put(paragraph, self.held.len()) {
                        self.held.push(found);
                    }
                }
                Block::Table(one) => {
                    let style = one.props.style.as_deref();
                    let style = style.and_then(|id| styles.table_style(id));
                    let cells = one.rows.iter_mut().flat_map(|row| &mut row.cells);
                    cells.for_each(|cell| self.mark(document, &mut cell.blocks, style.as_ref()));
                }
            }
        }
    }

    fn looked(&self, text: &str, palette: &mut Palette) -> Option<String> {
        let mut out = text.to_owned();
        for (name, on) in [(BEGINS, true), (ENDS, false)] {
            out = replaced(&out, name, |index| {
                let look = self.looks.get(index)?;
                let entry = look.colour().map(|colour| palette.entry(colour));
                Some(look.words(on, entry))
            })?;
        }
        Some(out)
    }
}

fn replaced(
    text: &str,
    name: &str,
    mut words: impl FnMut(usize) -> Option<String>,
) -> Option<String> {
    let mut parts = text.split(name);
    let mut out = parts.next()?.to_owned();
    for part in parts {
        let (index, after) = part.split_once('.')?;
        out.push_str(&words(index.parse().ok()?)?);
        out.push_str(after);
    }
    Some(out)
}

fn put(paragraph: &mut Paragraph, index: usize) -> bool {
    let object = told(format!("{MARK}{index}."));
    let look = Default::default();
    paragraph.insert_object(0, object, &look).is_ok()
}

pub(crate) fn measured(document: &Document) -> Measures {
    let mut out = document.clone();
    let mut found = Measures {
        document: Document::new(),
        held: Vec::new(),
        looks: Vec::new(),
    };
    found.mark(document, &mut out.body, None);
    for part in out.parts.values_mut() {
        found.mark(document, &mut part.blocks, None);
    }
    found.document = out;
    found
}

impl Measures {
    pub(crate) fn set_in(&self, text: &str) -> Option<String> {
        let table = text.find(COLOURS)? + COLOURS.len();
        let end = table + text.get(table..)?.find('}')?;
        let first = 1 + text.get(table..end)?.matches(';').count();
        let mut palette = Palette {
            colours: Vec::new(),
            first,
        };
        let rest = replaced(text.get(end..)?, MARK, |index| {
            Some(words(self.held.get(index)?, &mut palette))
        })?;
        let rest = self.looked(&rest, &mut palette)?;
        let rest = rest.replacen("\\viewkind4", "\\viewkind4\\htmautsp", 1);
        let mut out = text.get(..end)?.to_owned();
        for Rgb(red, green, blue) in palette.colours {
            let _ = write!(out, "\\red{red}\\green{green}\\blue{blue};");
        }
        out.push_str(&rest);
        Some(out)
    }
}
