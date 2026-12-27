use std::fmt::Write as _;

use wordcraft_engine::doc::Paragraph;
use wordcraft_engine::doc::props::{CharProps, Rgb, Underline, VertAlign};
use wordcraft_engine::doc::resolve::ResolvedChar;

const LINES: &[(Underline, &str)] = &[
    (Underline::Words, "ulw"),
    (Underline::Double, "uldb"),
    (Underline::Thick, "ulth"),
    (Underline::Dotted, "uld"),
    (Underline::Dash, "uldash"),
    (Underline::DotDash, "uldashd"),
    (Underline::DotDotDash, "uldashdd"),
    (Underline::Wave, "ulwave"),
    (Underline::DoubleWave, "ululdbwave"),
];
const FLAGS: [&str; 8] = [
    "caps", "scaps", "v", "striked", "outl", "shad", "embo", "impr",
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Look {
    flags: [bool; 8],
    spacing: i32,
    scale: i32,
    raised: i32,
    line: Option<Underline>,
    colour: Option<Rgb>,
    entry: Option<usize>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            flags: [false; 8],
            spacing: 0,
            scale: 100,
            raised: 0,
            line: None,
            colour: None,
            entry: None,
        }
    }
}

impl From<&ResolvedChar> for Look {
    fn from(held: &ResolvedChar) -> Self {
        Self {
            flags: [
                held.caps,
                held.small_caps,
                held.hidden,
                held.double_strike,
                held.outline,
                held.shadow,
                held.emboss,
                held.engrave,
            ],
            spacing: (held.spacing * 20.0).round() as i32,
            scale: held.scale.round() as i32,
            raised: (held.position * 2.0).round() as i32,
            line: LINES
                .iter()
                .map(|(line, _)| *line)
                .find(|line| *line == held.underline),
            colour: held.underline_color,
            entry: None,
        }
    }
}

impl Look {
    pub(crate) fn colour(&self) -> Option<Rgb> {
        self.colour
    }

    pub(crate) fn words(&self, on: bool, entry: Option<usize>) -> String {
        let mut out = String::new();
        let mut say = |word: &str, value: i32| {
            let _ = write!(out, "\\{word}{value}");
        };
        for (name, _) in FLAGS.iter().zip(self.flags).filter(|(_, held)| *held) {
            say(name, i32::from(on));
        }
        if self.spacing != 0 {
            say("expndtw", if on { self.spacing } else { 0 });
        }
        if self.scale != 100 {
            say("charscalex", if on { self.scale } else { 100 });
        }
        if self.raised != 0 {
            let word = if self.raised > 0 { "up" } else { "dn" };
            say(word, if on { self.raised.abs() } else { 0 });
        }
        if let Some((_, word)) = LINES.iter().find(|(line, _)| Some(*line) == self.line) {
            say(word, i32::from(on));
        }
        if let Some(entry) = entry.and_then(|entry| i32::try_from(entry).ok()) {
            say("ulc", if on { entry } else { 0 });
        }
        out.push(' ');
        out
    }

    pub(crate) fn hear(&mut self, name: &str, number: Option<i32>) {
        let on = number != Some(0);
        if let Some((_, held)) = FLAGS
            .iter()
            .zip(&mut self.flags)
            .find(|(one, _)| **one == name)
        {
            *held = on;
            return;
        }
        if let Some((line, _)) = LINES.iter().find(|(_, one)| *one == name) {
            self.line = on.then_some(*line);
            return;
        }
        match name {
            "plain" => *self = Self::default(),
            "ul" | "ulnone" => self.line = None,
            "expndtw" => self.spacing = number.unwrap_or_default(),
            "charscalex" => self.scale = number.unwrap_or(100),
            "up" => self.raised = number.unwrap_or(6),
            "dn" => self.raised = -number.unwrap_or(6),
            "ulc" => {
                self.entry = number
                    .and_then(|at| usize::try_from(at).ok())
                    .filter(|at| *at > 0)
            }
            _ => (),
        }
    }

    pub(crate) fn hides(name: &str) -> bool {
        name == FLAGS[2]
    }

    pub(crate) fn give(&self, props: &mut CharProps, colours: &[Option<Rgb>]) {
        let slots = [
            &mut props.caps,
            &mut props.small_caps,
            &mut props.hidden,
            &mut props.double_strike,
            &mut props.outline,
            &mut props.shadow,
            &mut props.emboss,
            &mut props.engrave,
        ];
        for (slot, _) in slots.into_iter().zip(self.flags).filter(|(_, on)| *on) {
            *slot = Some(true);
        }
        if self.flags[3] {
            props.strike = None;
        }
        if self.spacing != 0 {
            props.spacing = Some(self.spacing as f32 / 20.0);
        }
        if self.scale != 100 {
            props.scale = Some(self.scale as f32);
        }
        if self.raised != 0 {
            props.position = Some(self.raised as f32 / 2.0);
            props.vert_align = props.vert_align.filter(|held| *held == VertAlign::Baseline);
        }
        if self.line.is_some() {
            props.underline = self.line;
        }
        if let Some(colour) = self.entry.and_then(|at| *colours.get(at)?) {
            props.underline_color = Some(colour);
        }
    }
}

pub(crate) type Looked<'a> = dyn Fn(&CharProps) -> Look + 'a;

pub(crate) fn look_marks(
    paragraph: &mut Paragraph,
    names: (&str, &str),
    look: &Looked<'_>,
    held: &mut Vec<Look>,
) {
    let mut spots = Vec::new();
    for (range, props) in paragraph.run_ranges() {
        let found = look(props);
        if found == Look::default() || range.is_empty() {
            continue;
        }
        let index = held.len();
        held.push(found);
        spots.push((range.start, format!("{}{index}.", names.0), props.clone()));
        let text = paragraph.text.get(range.clone()).unwrap_or_default();
        for (at, one) in text.char_indices().filter(|(_, one)| *one == '\u{fffc}') {
            let after = range.start + at + one.len_utf8();
            if after < range.end {
                spots.push((after, format!("{}{index}.", names.0), props.clone()));
            }
        }
        spots.push((range.end, format!("{}{index}.", names.1), props.clone()));
    }
    for (at, text, props) in spots.iter().rev() {
        let _ = paragraph.insert_text(*at, text, props);
    }
    for range in hidden(paragraph, look) {
        let _ = paragraph.format(range.start, range.end, &|props| props.hidden = Some(false));
    }
}

fn hidden(paragraph: &Paragraph, look: &Looked<'_>) -> Vec<std::ops::Range<usize>> {
    let runs = paragraph.run_ranges();
    let hidden = runs.filter(|(_, props)| look(props).flags[2]);
    hidden.map(|(range, _)| range).collect()
}
