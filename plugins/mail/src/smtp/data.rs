use crate::proof::Witness;

#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Start,
    Text,
    Return,
    Dot,
    DotReturn,
}

pub struct Body {
    at: At,
    pub is_broken: bool,
}

impl Body {
    pub fn new() -> Self {
        Self {
            at: At::Start,
            is_broken: false,
        }
    }

    fn text(&mut self, byte: u8, out: &mut Vec<u8>) {
        if byte == b'\r' {
            self.at = At::Return;
            return;
        }
        self.is_broken |= byte == b'\n';
        out.push(byte);
        self.at = At::Text;
    }

    pub fn feed(&mut self, bytes: &[u8], out: &mut Vec<u8>) -> Option<usize> {
        for (index, byte) in bytes.iter().copied().enumerate() {
            match (self.at, byte) {
                (At::Start, b'.') => self.at = At::Dot,
                (At::Dot, b'\r') => self.at = At::DotReturn,
                (At::DotReturn, b'\n') => return Some(index + 1),
                (At::Return, b'\n') => {
                    out.extend_from_slice(b"\r\n");
                    self.at = At::Start;
                }
                (At::Return | At::DotReturn, _) => {
                    self.is_broken = true;
                    out.push(b'\r');
                    self.text(byte, out);
                }
                _ => self.text(byte, out),
            }
        }
        None
    }
}

#[derive(Default)]
pub struct Breaks {
    last: u8,
    pub is_broken: bool,
}

impl Breaks {
    pub fn feed(&mut self, bytes: &[u8]) {
        for byte in bytes.iter().copied() {
            self.is_broken |= (byte == b'\n') != (self.last == b'\r');
            self.last = byte;
        }
    }
}

#[derive(Default)]
pub struct Pile {
    pub witness: Option<Witness>,
    pub pieces: Vec<String>,
    pub open: Vec<u8>,
    pub size: usize,
}

impl Pile {
    pub fn heard(&mut self, before: usize) {
        if let Some(witness) = self.witness.as_mut() {
            witness.feed(&self.open[before..]);
        }
    }
}
