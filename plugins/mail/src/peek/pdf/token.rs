#[derive(Clone, Debug, PartialEq)]
pub enum Token<'a> {
    Name(&'a [u8]),
    Number(f32),
    Text(Vec<u8>),
    Open,
    Close,
    List,
    ListEnd,
    Word(&'a [u8]),
}

pub struct Tokens<'a> {
    bytes: &'a [u8],
    pub at: usize,
}

const fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | 9 | 10 | 12 | 13 | 32)
}

const fn is_mark(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

fn digit(byte: u8) -> Option<u8> {
    char::from(byte)
        .to_digit(16)
        .and_then(|digit| u8::try_from(digit).ok())
}

impl<'a> Tokens<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn take(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.at += 1;
        Some(byte)
    }

    fn until(&mut self, ends: impl Fn(u8) -> bool) -> &'a [u8] {
        let rest = self.bytes.get(self.at..).unwrap_or_default();
        let end = rest.iter().position(|byte| ends(*byte));
        let found = &rest[..end.unwrap_or(rest.len())];
        self.at += found.len();
        found
    }

    fn escaped(&mut self, out: &mut Vec<u8>) {
        let Some(byte) = self.take() else {
            return;
        };
        match byte {
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'\n' => {}
            b'\r' => {
                if self.peek() == Some(b'\n') {
                    self.at += 1;
                }
            }
            b'0'..=b'7' => {
                let mut code = byte - b'0';
                for _ in 0..2 {
                    let Some(next @ b'0'..=b'7') = self.peek() else {
                        break;
                    };
                    self.at += 1;
                    code = code.wrapping_mul(8).wrapping_add(next - b'0');
                }
                out.push(code);
            }
            other => out.push(other),
        }
    }

    fn text(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut depth = 1;
        while let Some(byte) = self.take() {
            match byte {
                b'\\' => {
                    self.escaped(&mut out);
                    continue;
                }
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            out.push(byte);
        }
        out
    }

    fn hex(&mut self) -> Vec<u8> {
        let inside = self.until(|byte| byte == b'>');
        self.at += 1;
        let digits: Vec<u8> = inside.iter().filter_map(|byte| digit(*byte)).collect();
        digits
            .chunks(2)
            .map(|two| two[0] << 4 | two.get(1).copied().unwrap_or(0))
            .collect()
    }

    pub fn skip_picture(&mut self) {
        while let Some(rest) = self.bytes.get(self.at..) {
            let Some(place) = rest.windows(2).position(|two| two == b"EI") else {
                self.at = self.bytes.len();
                return;
            };
            self.at += place + 2;
            let is_before = place > 0 && is_space(rest[place - 1]);
            if is_before && rest.get(place + 2).is_none_or(|byte| is_space(*byte)) {
                return;
            }
        }
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        loop {
            self.until(|byte| !is_space(byte));
            if self.peek()? != b'%' {
                break;
            }
            self.until(|byte| matches!(byte, b'\n' | b'\r'));
        }
        let first = self.peek()?;
        if !is_mark(first) {
            let word = self.until(|byte| is_space(byte) || is_mark(byte));
            let number = matches!(first, b'0'..=b'9' | b'+' | b'-' | b'.')
                .then(|| std::str::from_utf8(word).ok()?.parse().ok())
                .flatten();
            return Some(number.map_or(Token::Word(word), Token::Number));
        }
        self.at += 1;
        Some(match first {
            b'/' => Token::Name(self.until(|byte| is_space(byte) || is_mark(byte))),
            b'(' => Token::Text(self.text()),
            b'[' => Token::List,
            b']' => Token::ListEnd,
            b'<' if self.peek() == Some(b'<') => {
                self.at += 1;
                Token::Open
            }
            b'<' => Token::Text(self.hex()),
            b'>' if self.peek() == Some(b'>') => {
                self.at += 1;
                Token::Close
            }
            _ => Token::Word(&[]),
        })
    }
}

pub fn value<'a>(dict: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    pairs(dict)
        .into_iter()
        .find_map(|(name, value)| (name == key).then_some(value))
}

pub fn pairs(dict: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut tokens = Tokens::new(dict);
    let mut all = Vec::new();
    if tokens.next() != Some(Token::Open) {
        return all;
    }
    let mut key = None;
    let mut start = 0;
    let mut depth = 0_u32;
    loop {
        let before = tokens.at;
        let Some(token) = tokens.next() else {
            return all;
        };
        let is_fresh = dict[start..before].iter().all(|byte| is_space(*byte));
        let is_end = depth == 0 && token == Token::Close;
        match (&token, key) {
            (Token::Name(name), None) if depth == 0 => {
                key = Some(*name);
                start = tokens.at;
            }
            (Token::Name(name), Some(known)) if depth == 0 && !is_fresh => {
                all.push((known, &dict[start..before]));
                key = Some(*name);
                start = tokens.at;
            }
            (_, Some(known)) if is_end => all.push((known, &dict[start..before])),
            (Token::Open | Token::List, _) => depth += 1,
            (Token::Close | Token::ListEnd, _) => depth = depth.saturating_sub(1),
            _ => {}
        }
        if is_end {
            return all;
        }
    }
}

pub fn references(value: &[u8]) -> Vec<u32> {
    let mut held = [None, None];
    let mut all = Vec::new();
    for token in Tokens::new(value) {
        if token == Token::Word(b"R")
            && let Some(number) = held[0]
        {
            all.push(number as u32);
        }
        let number = match token {
            Token::Number(number) => Some(number),
            _ => None,
        };
        held = [held[1], number];
    }
    all
}

pub fn number(value: Option<&[u8]>) -> Option<f32> {
    match Tokens::new(value?).next()? {
        Token::Number(number) => Some(number),
        _ => None,
    }
}

pub fn is_named(value: Option<&[u8]>, name: &[u8]) -> bool {
    value.is_some_and(|value| Tokens::new(value).any(|token| token == Token::Name(name)))
}
