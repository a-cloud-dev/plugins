use serde_json::{Value, json};
use wordcraft_engine::Selection;
use wordcraft_engine::cmd::insert::format_date_in;
use wordcraft_engine::doc::control::{ContentControl, ControlKind, ControlRange};
use wordcraft_engine::doc::props::{Align, Border, BorderStyle, Borders, Rgb, TextColor};
use wordcraft_engine::doc::section::SectionProps;
use wordcraft_engine::doc::{Block, CharProps, InlineObject, Paragraph, Pos, StoryRef};

use crate::Editor;

pub const COVER: &str = "surface.cover";

const GALLERY: &str = "Cover Pages";
const FIRST_PAGE: &str = "cover-first-page";
const FIELDS: [&str; 4] = ["title", "subtitle", "author", "date"];
const ACCENT: usize = 4;
const BLUE: Rgb = Rgb(0x2F, 0x62, 0xC9);
const WHITE: Rgb = Rgb(0xFF, 0xFF, 0xFF);
const GREY: Rgb = Rgb(0x59, 0x59, 0x59);
const NONE: &str = "there is no cover page";

struct Line {
    field: usize,
    size: f32,
    bold: bool,
    colour: Option<Rgb>,
    before: f32,
}

const fn line(field: usize, size: f32, bold: bool, colour: Option<Rgb>, before: f32) -> Line {
    Line {
        field,
        size,
        bold,
        colour,
        before,
    }
}

fn border(width: f32, space: f32, colour: Rgb) -> Option<Border> {
    Some(Border {
        style: BorderStyle::Single,
        width,
        color: Some(colour),
        space,
    })
}

fn lines(name: &str, high: f32, accent: Rgb) -> [Line; 4] {
    let tinted = Some(accent);
    let grey = Some(GREY);
    let white = Some(WHITE);
    let foot = |colour, before| {
        [
            line(2, 12.0, true, colour, before),
            line(3, 12.0, false, grey, 0.0),
        ]
    };
    let ([title, subtitle], [name, date]) = match name {
        "centred" => (
            [
                line(0, 34.0, true, tinted, high * 0.3),
                line(1, 16.0, false, grey, 0.0),
            ],
            foot(None, high * 0.31),
        ),
        "filled" => (
            [
                line(0, 40.0, true, white, high * 0.22),
                line(1, 16.0, false, white, 0.0),
            ],
            foot(None, high * 0.36),
        ),
        "edge" => (
            [
                line(0, 38.0, true, None, high * 0.28),
                line(1, 16.0, false, tinted, 0.0),
            ],
            foot(None, high * 0.31),
        ),
        "large" => (
            [
                line(0, 54.0, true, tinted, 0.0),
                line(1, 20.0, false, None, 6.0),
            ],
            foot(None, high * 0.45),
        ),
        _ => (
            [
                line(0, 40.0, true, tinted, high * 0.3),
                line(1, 16.0, false, grey, 8.0),
            ],
            foot(tinted, high * 0.35),
        ),
    };
    [title, subtitle, name, date]
}

fn frame(name: &str, accent: Rgb) -> Option<Borders> {
    let side = |width, space| border(width, space, accent);
    Some(match name {
        "centred" => Borders {
            top: side(1.5, 14.0),
            bottom: side(1.5, 14.0),
            ..Borders::default()
        },
        "filled" => Borders {
            top: side(6.0, 24.0),
            left: side(6.0, 12.0),
            bottom: side(6.0, 24.0),
            right: side(6.0, 12.0),
            ..Borders::default()
        },
        "edge" => Borders {
            left: side(6.0, 16.0),
            ..Borders::default()
        },
        "large" => return None,
        _ => Borders {
            bottom: side(2.0, 6.0),
            ..Borders::default()
        },
    })
}

fn is_framed(name: &str, field: usize) -> bool {
    match field {
        0 => true,
        1 => matches!(name, "centred" | "filled" | "edge"),
        _ => false,
    }
}

fn paragraph(name: &str, line: &Line, accent: Rgb, text: &str, hint: &str) -> Paragraph {
    let mut made = Paragraph::new();
    made.props.align = Some(if name == "centred" {
        Align::Center
    } else {
        Align::Left
    });
    made.props.space_before = Some(line.before);
    made.props.space_after = Some(6.0);
    if is_framed(name, line.field) {
        made.props.borders = frame(name, accent);
        made.props.shading = (name == "filled").then_some(accent);
    }
    let looks = CharProps {
        size: Some(line.size),
        bold: Some(line.bold),
        color: line.colour.map(TextColor::Rgb),
        ..CharProps::default()
    };
    let mut control = ContentControl::new(ControlKind::Text { multi_line: false });
    control.tag = format!("cover-{}", FIELDS[line.field]);
    hint.trim_matches(['[', ']']).clone_into(&mut control.title);
    hint.clone_into(&mut control.placeholder_text);
    control.showing_placeholder = text.is_empty();
    control.run_props = Some(looks.clone());
    let shown = if text.is_empty() { hint } else { text };
    let _ = made.insert_object(0, start(control), &looks);
    let _ = made.insert_text(made.len(), shown, &looks);
    let _ = made.insert_object(made.len(), InlineObject::ControlEnd, &looks);
    made
}

fn is_cover(control: &ContentControl) -> bool {
    matches!(&control.kind, ControlKind::Gallery { gallery, .. } if gallery == GALLERY)
}

fn start(control: ContentControl) -> InlineObject {
    InlineObject::ControlStart {
        control: Box::new(control),
    }
}

impl Editor {
    fn covers(&self) -> Option<ControlRange> {
        let ranges = self.session.doc.control_ranges(StoryRef::Body);
        ranges.into_iter().find(|range| is_cover(&range.control))
    }

    pub(crate) fn has_cover(&self) -> bool {
        let first = self.session.doc.body.first();
        first.and_then(|block| block.as_para()).is_some_and(|first| {
            let mut objects = first.objects.iter();
            objects.any(|object| matches!(object, InlineObject::ControlStart { control } if is_cover(control)))
        })
    }

    pub(crate) fn accent(&self) -> Rgb {
        let colours = &self.session.doc.settings.theme_colors;
        colours.get(ACCENT).copied().unwrap_or(BLUE)
    }

    fn written_on(&self, cover: &ControlRange) -> [Option<String>; 4] {
        let ranges = self.session.doc.control_ranges(StoryRef::Body);
        FIELDS.map(|field| {
            let tag = format!("cover-{field}");
            let held = ranges
                .iter()
                .find(|range| range.control.tag == tag && cover.contains(&range.start))?;
            let is_written = !held.control.showing_placeholder;
            Some(if is_written {
                self.session.doc.control_text(held)
            } else {
                String::new()
            })
        })
    }

    fn take_away(&mut self, cover: &ControlRange) {
        let index = |at: &Pos| at.path.0.first().map_or(0, |at| *at as usize);
        let (first, last) = (index(&cover.start), index(&cover.end));
        let body = &mut self.session.doc.body;
        body.drain(first..(last + 1).min(body.len()));
        if body.is_empty() {
            body.push(Block::Para(Paragraph::new()).into());
        }
    }

    fn high(&self) -> f32 {
        let sections = self.session.doc.sections();
        let page = sections.first().map(|(_, page)| *page);
        page.map_or(650.0, |page: &SectionProps| {
            (page.page_h - page.margin_top - page.margin_bottom).max(200.0)
        })
    }

    fn first_section(&mut self) -> &mut SectionProps {
        self.session.doc.section_mut(0)
    }

    fn frees_first_page(&mut self, held: Option<&ControlRange>) -> bool {
        let section = self.first_section();
        let was_set = std::mem::replace(&mut section.title_page, true);
        !was_set || held.is_some_and(|held| held.control.tag == FIRST_PAGE)
    }

    fn give_first_page_back(&mut self, held: &ControlRange) {
        let section = self.first_section();
        let parts = [section.headers.first, section.footers.first];
        let doc = &self.session.doc;
        let mut parts = parts.into_iter().flatten().map(StoryRef::Part);
        let is_written = parts.any(|part| !doc.plain_text(part).trim().is_empty());
        if held.control.tag == FIRST_PAGE && !is_written {
            self.first_section().title_page = false;
        }
    }

    fn cover_blocks(&self, name: &str, written: [Option<String>; 4], tag: &str) -> Vec<Block> {
        let is_german = self.writes_german();
        let hints = if is_german {
            ["[Titel]", "[Untertitel]", "[Name]", "[Datum]"]
        } else {
            ["[Title]", "[Subtitle]", "[Name]", "[Date]"]
        };
        let today = if is_german {
            format_date_in("d. MMMM yyyy", Some("de"))
        } else {
            format_date_in("MMMM d, yyyy", None)
        };
        let own = [
            String::new(),
            String::new(),
            self.session.author.clone(),
            today,
        ];
        let accent = self.accent();
        let mut made: Vec<Paragraph> = lines(name, self.high(), accent)
            .iter()
            .zip(written)
            .zip(own)
            .map(|((line, written), own)| {
                let text = written.unwrap_or(own);
                paragraph(name, line, accent, &text, hints[line.field])
            })
            .collect();
        let plain = CharProps::default();
        let mut gallery = ContentControl::new(ControlKind::Gallery {
            list: false,
            gallery: GALLERY.into(),
            category: String::new(),
            unique: true,
        });
        gallery.block = true;
        tag.clone_into(&mut gallery.tag);
        if let Some(first) = made.first_mut() {
            let _ = first.insert_object(0, start(gallery), &plain);
        }
        let mut last = Paragraph::new();
        let _ = last.insert_text(0, "\u{000C}", &plain);
        let _ = last.insert_object(last.len(), InlineObject::ControlEnd, &plain);
        made.push(last);
        made.into_iter().map(Block::Para).collect()
    }

    pub(crate) fn cover(&mut self, params: &Value) -> Result<Value, String> {
        self.may_change_all("insert.coverPage")?;
        let held = self.covers();
        let is_removed = params["remove"] == true;
        if is_removed && held.is_none() {
            return Err(NONE.into());
        }
        let written = held.as_ref().map(|held| self.written_on(held));
        let name = params["look"].as_str().unwrap_or("line");
        self.session.checkpoint("Cover Page");
        if let Some(held) = &held {
            self.take_away(held);
        }
        if is_removed {
            held.iter().for_each(|held| self.give_first_page_back(held));
        } else {
            let is_ours = self.frees_first_page(held.as_ref());
            let tag = if is_ours { FIRST_PAGE } else { "" };
            let blocks = self.cover_blocks(name, written.unwrap_or_default(), tag);
            let body = &mut self.session.doc.body;
            body.splice(0..0, blocks.into_iter().map(Into::into));
        }
        self.session.sel = Selection::caret(self.start_of_cover());
        self.session.touch();
        self.repaint = true;
        Ok(json!({ "value": null, "requests": std::mem::take(&mut self.session.ui_requests) }))
    }

    fn start_of_cover(&self) -> Pos {
        let ranges = self.session.doc.control_ranges(StoryRef::Body);
        let title = ranges
            .iter()
            .find(|range| range.control.tag == "cover-title");
        title.map_or_else(
            || self.session.doc.start_of(StoryRef::Body),
            ControlRange::content_start,
        )
    }
}
