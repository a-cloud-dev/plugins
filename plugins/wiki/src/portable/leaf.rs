use std::collections::HashMap;
use std::rc::Rc;

use lopdf::{Dictionary, Document, Object, ObjectId};

use super::font::{Font, entry, number};
use super::lines::{Lines, Matrix};
use super::tokens::{Token, Tokens};

const DEEPEST: usize = 8;
const MOST_FORMS: usize = 400;
const MOST_TEXT: usize = 400_000;

#[derive(Clone)]
struct State {
    page: Matrix,
    font: Option<Rc<Font>>,
    size: f64,
    between: f64,
    words: f64,
    wide: f64,
    leading: f64,
    rise: f64,
}

pub struct Reader<'a> {
    document: &'a Document,
    fonts: HashMap<ObjectId, Rc<Font>>,
    lines: Lines,
    forms: usize,
}

struct Text {
    state: State,
    kept: Vec<State>,
    at: Matrix,
    line: Matrix,
}

fn numbers(operands: &[Token]) -> Vec<f64> {
    let numbers = operands.iter().filter_map(|token| match token {
        Token::Number(number) => Some(*number),
        _ => None,
    });
    numbers.collect()
}

fn matrix(operands: &[f64]) -> Option<Matrix> {
    operands.try_into().ok().map(Matrix)
}

impl Text {
    const fn new(page: Matrix) -> Self {
        Self {
            state: State {
                page,
                font: None,
                size: 1.0,
                between: 0.0,
                words: 0.0,
                wide: 1.0,
                leading: 0.0,
                rise: 0.0,
            },
            kept: Vec::new(),
            at: Matrix::SAME,
            line: Matrix::SAME,
        }
    }

    fn next_line(&mut self, x: f64, y: f64) {
        self.line = Matrix::moved(x, y).then(self.line);
        self.at = self.line;
    }

    fn shift(&mut self, along: f64) {
        self.at = Matrix::moved(along * self.state.wide, 0.0).then(self.at);
    }

    fn change(&mut self, word: &str, values: &[f64]) {
        let state = &mut self.state;
        match (word, values) {
            ("q", _) if self.kept.len() < 256 => self.kept.push(state.clone()),
            ("Q", _) => {
                if let Some(kept) = self.kept.pop() {
                    *state = kept;
                }
            }
            ("cm", values) => {
                state.page = matrix(values).unwrap_or(Matrix::SAME).then(state.page);
            }
            ("BT", _) => (self.at, self.line) = (Matrix::SAME, Matrix::SAME),
            ("Tc", [value]) => state.between = *value,
            ("Tw", [value]) => state.words = *value,
            ("Tz", [value]) => state.wide = value / 100.0,
            ("TL", [value]) => state.leading = *value,
            ("Ts", [value]) => state.rise = *value,
            ("Tm", values) => {
                self.line = matrix(values).unwrap_or(self.line);
                self.at = self.line;
            }
            ("TD", [x, y]) => {
                state.leading = -y;
                self.next_line(*x, *y);
            }
            ("Td", [x, y]) => self.next_line(*x, *y),
            ("T*" | "'" | "\"", _) => {
                if let [words, between] = values {
                    (state.words, state.between) = (*words, *between);
                }
                let down = -state.leading;
                self.next_line(0.0, down);
            }
            _ => {}
        }
    }

    fn placed(&self) -> Matrix {
        let size = self.state.size;
        let own = Matrix([size * self.state.wide, 0.0, 0.0, size, 0.0, self.state.rise]);
        own.then(self.at).then(self.state.page)
    }

    fn show(&mut self, shown: &[u8], lines: &mut Lines) {
        let Some(font) = self.state.font.clone() else {
            return;
        };
        for glyph in font.glyphs(shown) {
            let from = self.placed();
            let words = if glyph.is_blank {
                self.state.words
            } else {
                0.0
            };
            let along = glyph.width.mul_add(self.state.size, self.state.between);
            self.shift(along + words);
            lines.put(&glyph.text, from, self.placed());
        }
    }
}

impl<'a> Reader<'a> {
    pub fn new(document: &'a Document) -> Self {
        Self {
            document,
            fonts: HashMap::new(),
            lines: Lines::default(),
            forms: 0,
        }
    }

    fn of_kind(&self, held: &'a Dictionary, kind: &[u8], name: &str) -> Option<&'a Object> {
        let named = entry(self.document, held, kind)?.as_dict().ok()?;
        named.get(name.as_bytes()).ok()
    }

    fn font(&mut self, resources: &'a Dictionary, name: &str) -> Option<Rc<Font>> {
        let object = self.of_kind(resources, b"Font", name)?;
        let id = object.as_reference().ok();
        if let Some(font) = id.and_then(|id| self.fonts.get(&id)) {
            return Some(Rc::clone(font));
        }
        let (_, found) = self.document.dereference(object).ok()?;
        let font = Rc::new(Font::read(self.document, found.as_dict().ok()?));
        if let Some(id) = id {
            self.fonts.insert(id, Rc::clone(&font));
        }
        Some(font)
    }

    fn form(
        &mut self,
        object: &'a Object,
        around: Option<&'a Dictionary>,
        on: Matrix,
        depth: usize,
    ) {
        self.forms += 1;
        let Ok((_, Object::Stream(form))) = self.document.dereference(object) else {
            return;
        };
        let kind = entry(self.document, &form.dict, b"Subtype");
        let is_form = kind.is_some_and(|kind| kind.as_name_str().is_ok_and(|kind| kind == "Form"));
        if !is_form || self.forms > MOST_FORMS || depth > DEEPEST {
            return;
        }
        let Ok(bytes) = form.get_plain_content() else {
            return;
        };
        let own = entry(self.document, &form.dict, b"Resources").and_then(|own| own.as_dict().ok());
        let place = entry(self.document, &form.dict, b"Matrix").and_then(|own| own.as_array().ok());
        let place = place.into_iter().flatten();
        let place: Vec<f64> = place
            .filter_map(|value| number(self.document, value))
            .collect();
        let place = matrix(&place).unwrap_or(Matrix::SAME);
        self.run(&bytes, own.or(around), place.then(on), depth);
    }

    fn act(
        &mut self,
        word: &str,
        operands: &[Token],
        text: &mut Text,
        resources: Option<&'a Dictionary>,
        depth: usize,
    ) {
        let first = operands.first();
        match (word, first) {
            ("Tf", Some(Token::Name(name))) => {
                let font = resources.and_then(|held| self.font(held, name));
                text.state.font = font;
                text.state.size = numbers(operands).first().copied().unwrap_or(1.0);
            }
            ("Do", Some(Token::Name(name))) => {
                let form = resources.and_then(|held| self.of_kind(held, b"XObject", name));
                if let Some(form) = form {
                    self.form(form, resources, text.state.page, depth + 1);
                }
            }
            ("Tj" | "TJ" | "'" | "\"", _) => {
                text.change(word, &numbers(operands));
                for operand in operands {
                    match operand {
                        Token::Text(shown) => text.show(shown, &mut self.lines),
                        Token::Number(back) if word == "TJ" => {
                            text.shift(-back / 1000.0 * text.state.size);
                        }
                        _ => {}
                    }
                }
            }
            _ => text.change(word, &numbers(operands)),
        }
    }

    fn run(&mut self, bytes: &[u8], resources: Option<&'a Dictionary>, on: Matrix, depth: usize) {
        let mut text = Text::new(on);
        let mut operands = Vec::new();
        let mut tokens = Tokens::new(bytes);
        while let Some(token) = tokens.next() {
            let Token::Word(word) = token else {
                operands.push(token);
                continue;
            };
            if self.lines.text.len() > MOST_TEXT {
                return;
            }
            match word.as_str() {
                "ID" => tokens.leave_picture(),
                "<<" | ">>" | "true" | "false" | "null" => continue,
                word => self.act(word, &operands, &mut text, resources, depth),
            }
            operands.clear();
        }
    }

    fn resources(&self, page: ObjectId) -> Option<&'a Dictionary> {
        let mut node = self.document.get_dictionary(page).ok()?;
        for _ in 0..64 {
            let held = entry(self.document, node, b"Resources");
            if let Some(held) = held.and_then(|held| held.as_dict().ok()) {
                return Some(held);
            }
            node = entry(self.document, node, b"Parent")?.as_dict().ok()?;
        }
        None
    }

    fn content(&self, page: &'a Dictionary) -> Vec<u8> {
        let Some(content) = entry(self.document, page, b"Contents") else {
            return Vec::new();
        };
        let parts = content
            .as_array()
            .map_or_else(|_| vec![content], |parts| parts.iter().collect());
        let parts = parts.into_iter().filter_map(|part| {
            let (_, part) = self.document.dereference(part).ok()?;
            part.as_stream().ok()?.get_plain_content().ok()
        });
        parts.collect::<Vec<_>>().join(&b'\n')
    }

    pub fn leaf(&mut self, page: ObjectId) -> String {
        let Ok(held) = self.document.get_dictionary(page) else {
            return String::new();
        };
        self.forms = 0;
        let resources = self.resources(page);
        self.run(&self.content(held), resources, Matrix::SAME, 0);
        let notes = entry(self.document, held, b"Annots").and_then(|notes| notes.as_array().ok());
        for note in notes.into_iter().flatten() {
            let note = self.document.dereference(note).ok();
            let look = note.and_then(|(_, note)| {
                let look = entry(self.document, note.as_dict().ok()?, b"AP")?;
                look.as_dict().ok()?.get(b"N").ok()
            });
            if let Some(look) = look {
                self.lines.end_line();
                self.form(look, resources, Matrix::SAME, 1);
            }
        }
        self.lines.end_line();
        std::mem::take(&mut self.lines).text
    }
}
