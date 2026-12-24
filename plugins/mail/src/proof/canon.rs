use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

const AT_ONCE: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Simple,
    Relaxed,
}

pub struct Body {
    form: Form,
    hash: Sha256,
    out: Vec<u8>,
    breaks: usize,
    is_spaced: bool,
    pub size: u64,
}

impl Body {
    pub fn new(form: Form) -> Self {
        Self {
            form,
            hash: Sha256::new(),
            out: Vec::with_capacity(AT_ONCE),
            breaks: 0,
            is_spaced: false,
            size: 0,
        }
    }

    fn put(&mut self, some: &[u8]) {
        self.out.extend_from_slice(some);
        self.size += some.len() as u64;
        if self.out.len() >= AT_ONCE {
            self.hash.update(&self.out);
            self.out.clear();
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        for byte in bytes.iter().copied() {
            match byte {
                b'\r' => {}
                b'\n' => {
                    self.is_spaced = false;
                    self.breaks += 1;
                }
                b' ' | b'\t' if self.form == Form::Relaxed => self.is_spaced = true,
                _ => {
                    for _ in 0..std::mem::take(&mut self.breaks) {
                        self.put(b"\r\n");
                    }
                    if std::mem::take(&mut self.is_spaced) {
                        self.put(b" ");
                    }
                    self.put(&[byte]);
                }
            }
        }
    }

    pub fn end(mut self) -> (Hash, u64) {
        if self.size > 0 || self.form == Form::Simple {
            self.put(b"\r\n");
        }
        self.hash.update(&self.out);
        (self.hash.finalize().into(), self.size)
    }
}

pub fn name_of(field: &[u8]) -> String {
    let end = field.iter().position(|byte| *byte == b':');
    let name = &field[..end.unwrap_or(field.len())];
    String::from_utf8_lossy(name).trim().to_ascii_lowercase()
}

fn value_of(field: &[u8]) -> &[u8] {
    let end = field.iter().position(|byte| *byte == b':');
    end.map_or(&[], |end| &field[end + 1..])
}

pub fn text_of(field: &[u8]) -> String {
    let text = String::from_utf8_lossy(value_of(field)).into_owned();
    text.replace(['\r', '\n'], "")
}

pub fn line(field: &[u8], form: Form) -> Vec<u8> {
    if form == Form::Simple {
        return field.to_vec();
    }
    let mut out = format!("{}:", name_of(field)).into_bytes();
    let words = value_of(field)
        .split(u8::is_ascii_whitespace)
        .filter(|word| !word.is_empty());
    for (index, word) in words.enumerate() {
        if index > 0 {
            out.push(b' ');
        }
        out.extend_from_slice(word);
    }
    out.extend_from_slice(b"\r\n");
    out
}
