use std::collections::HashMap;

use super::super::packed::Room;
use super::font::Font;
use super::objects::Objects;
use super::token::{Token, Tokens, is_named, references, value};

const DEEPEST: usize = 4;
const GAP: f32 = 0.2;
const MOST_FRAMES: usize = 200;

#[derive(Clone, Copy, Default)]
struct Spot {
    x: f32,
    y: f32,
    line: f32,
    scale: f32,
}

#[derive(Clone, Copy)]
struct Frame {
    x: f32,
    y: f32,
    scale: f32,
}

pub struct Reader<'o, 'b> {
    objects: &'o Objects<'b>,
    pub room: Room,
    pub out: String,
    most: usize,
    spot: Spot,
    frame: Frame,
    frames: Vec<Frame>,
    end: Option<(f32, f32)>,
    leading: f32,
}

fn numbers(held: &[Token<'_>]) -> Vec<f32> {
    held.iter()
        .filter_map(|token| match token {
            Token::Number(number) => Some(*number),
            _ => None,
        })
        .collect()
}

impl<'o, 'b> Reader<'o, 'b> {
    pub fn new(objects: &'o Objects<'b>, room: Room, most: usize) -> Self {
        Self {
            objects,
            room,
            out: String::new(),
            most,
            spot: Spot::default(),
            frame: Frame {
                x: 0.0,
                y: 0.0,
                scale: 1.0,
            },
            frames: Vec::new(),
            end: None,
            leading: 0.0,
        }
    }

    pub fn is_full(&self) -> bool {
        self.out.len() > self.most || self.room.left() == 0
    }

    fn step(&mut self, x: f32, y: f32) {
        let spot = &mut self.spot;
        spot.line += x * spot.scale;
        spot.x = spot.line;
        spot.y += y * spot.scale;
    }

    fn here(&self) -> (f32, f32) {
        let Frame { x, y, scale } = self.frame;
        (x + self.spot.x * scale, y + self.spot.y * scale)
    }

    fn arrive(&mut self, size: f32) {
        let height = (size * self.spot.scale * self.frame.scale).abs().max(0.1);
        let Some((x, y)) = self.end else {
            return;
        };
        let here = self.here();
        if self.out.ends_with(['\n', ' ']) {
            return;
        }
        if (y - here.1).abs() > height * 0.5 {
            self.out.push('\n');
        } else if here.0 - x > height * GAP {
            self.out.push(' ');
        }
    }

    fn say(&mut self, font: &Font, size: f32, text: &[u8]) {
        self.arrive(size);
        let width = font.say(text, &mut self.out);
        self.spot.x += width * size * self.spot.scale;
        self.end = Some(self.here());
    }

    fn draw(&mut self, resources: &[u8], name: &[u8], depth: usize) {
        let objects = self.objects;
        let found = objects.inside(resources, b"XObject");
        let found = found.and_then(|all| references(value(all, name)?).first().copied());
        let Some((id, dict)) = found.and_then(|id| Some((id, objects.dict(id)?))) else {
            return;
        };
        if depth >= DEEPEST || !is_named(value(dict, b"Subtype"), b"Form") {
            return;
        }
        if let Some(content) = objects.stream(id, &mut self.room) {
            let own = objects.inside(dict, b"Resources").unwrap_or(resources);
            self.read(&content, own, depth + 1);
        }
    }

    fn place(&mut self, word: &[u8], held: &[Token<'_>]) {
        match (word, numbers(held).as_slice()) {
            (b"BT", _) => {
                self.spot = Spot {
                    scale: 1.0,
                    ..Spot::default()
                }
            }
            (b"q", _) if self.frames.len() < MOST_FRAMES => self.frames.push(self.frame),
            (b"Q", _) => self.frame = self.frames.pop().unwrap_or(self.frame),
            (b"cm", [a, b, _, _, x, y]) => {
                let frame = &mut self.frame;
                frame.x += x * frame.scale;
                frame.y += y * frame.scale;
                frame.scale *= a.hypot(*b);
            }
            (b"Td", [x, y]) => self.step(*x, *y),
            (b"TD", [x, y]) => {
                self.leading = -y;
                self.step(*x, *y);
            }
            (b"TL", [leading]) => self.leading = *leading,
            (b"T*" | b"'" | b"\"", _) => self.step(0.0, -self.leading),
            (b"Tm", [a, b, _, _, x, y]) => {
                self.spot = Spot {
                    x: *x,
                    y: *y,
                    line: *x,
                    scale: a.hypot(*b).max(0.001),
                }
            }
            _ => {}
        }
    }

    pub fn read(&mut self, content: &[u8], resources: &[u8], depth: usize) {
        let fonts: HashMap<Vec<u8>, Font> = Font::all(self.objects, resources, &mut self.room);
        let mut font = None;
        let mut size = 1.0;
        let mut held: Vec<Token<'_>> = Vec::new();
        let mut tokens = Tokens::new(content);
        while let Some(token) = tokens.next() {
            let Token::Word(word) = token else {
                held.push(token);
                continue;
            };
            if self.is_full() {
                return;
            }
            self.place(word, &held);
            match (word, held.as_slice(), font) {
                (b"BI", ..) => tokens.skip_picture(),
                (b"Tf", [Token::Name(name), Token::Number(number)], _) => {
                    font = fonts.get(*name);
                    size = *number;
                }
                (b"Do", [Token::Name(name)], _) => self.draw(resources, name, depth),
                (b"Tj" | b"TJ" | b"'" | b"\"", all, Some(font)) => {
                    for one in all {
                        match one {
                            Token::Text(text) => self.say(font, size, text),
                            Token::Number(number) if word == b"TJ" => {
                                self.spot.x -= number / 1000.0 * size * self.spot.scale;
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            held.clear();
        }
    }
}
