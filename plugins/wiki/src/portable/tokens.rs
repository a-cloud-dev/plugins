#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Number(f64),
    Name(String),
    Text(Vec<u8>),
    Open,
    Close,
    Word(String),
}

pub struct Tokens<'a> {
    bytes: &'a [u8],
    at: usize,
}

const fn is_blank(byte: u8) -> bool {
    matches!(byte, 0 | b'\t' | b'\n' | 12 | b'\r' | b' ')
}

const fn is_edge(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

fn digit(byte: u8) -> Option<u8> {
    let value = char::from(byte).to_digit(16)?;
    u8::try_from(value).ok()
}

fn number(word: &str) -> Option<f64> {
    let first = word.bytes().next()?;
    if !first.is_ascii_digit() && !matches!(first, b'+' | b'-' | b'.') {
        return None;
    }
    let turned = word.trim_start_matches("--");
    turned.parse().ok().filter(|value: &f64| value.is_finite())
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

    fn skip_blanks(&mut self) {
        while let Some(byte) = self.peek() {
            if byte == b'%' {
                while self
                    .peek()
                    .is_some_and(|byte| !matches!(byte, b'\n' | b'\r'))
                {
                    self.at += 1;
                }
            } else if is_blank(byte) {
                self.at += 1;
            } else {
                return;
            }
        }
    }

    fn run(&mut self) -> &'a [u8] {
        let from = self.at;
        while self
            .peek()
            .is_some_and(|byte| !is_blank(byte) && !is_edge(byte))
        {
            self.at += 1;
        }
        self.bytes.get(from..self.at).unwrap_or_default()
    }

    fn name(&mut self) -> String {
        let run = self.run();
        let mut name = Vec::with_capacity(run.len());
        let mut at = 0;
        while let Some(&byte) = run.get(at) {
            let high = run.get(at + 1).copied().and_then(digit);
            let low = run.get(at + 2).copied().and_then(digit);
            if let (b'#', Some(high), Some(low)) = (byte, high, low) {
                name.push(high * 16 + low);
                at += 3;
            } else {
                name.push(byte);
                at += 1;
            }
        }
        String::from_utf8_lossy(&name).into_owned()
    }

    fn octal(&mut self, first: u8) -> u8 {
        let mut value = u32::from(first - b'0');
        for _ in 0..2 {
            let Some(next @ b'0'..=b'7') = self.peek() else {
                break;
            };
            value = value * 8 + u32::from(next - b'0');
            self.at += 1;
        }
        value.to_le_bytes()[0]
    }

    fn escaped(&mut self) -> Option<u8> {
        Some(match self.take()? {
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'b' => 8,
            b'f' => 12,
            b'\r' => {
                if self.peek() == Some(b'\n') {
                    self.at += 1;
                }
                return None;
            }
            b'\n' => return None,
            first @ b'0'..=b'7' => self.octal(first),
            other => other,
        })
    }

    fn text(&mut self) -> Vec<u8> {
        let mut text = Vec::new();
        let mut depth = 0_u32;
        while let Some(byte) = self.take() {
            match byte {
                b'\\' => {
                    text.extend(self.escaped());
                    continue;
                }
                b'(' => depth += 1,
                b')' if depth == 0 => break,
                b')' => depth -= 1,
                _ => {}
            }
            text.push(byte);
        }
        text
    }

    fn hexadecimal(&mut self) -> Vec<u8> {
        let mut digits = Vec::new();
        while let Some(byte) = self.take() {
            if byte == b'>' {
                break;
            }
            digits.extend(digit(byte));
        }
        let pairs = digits.chunks(2);
        pairs
            .map(|pair| pair[0] * 16 + pair.get(1).copied().unwrap_or(0))
            .collect()
    }

    fn doubled(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.at += 1;
        }
        found
    }

    pub fn leave_picture(&mut self) {
        while let Some(rest) = self.bytes.get(self.at..) {
            let Some(found) = rest
                .windows(3)
                .position(|part| is_blank(part[0]) && part[1] == b'E' && part[2] == b'I')
            else {
                self.at = self.bytes.len();
                return;
            };
            self.at += found + 3;
            let after = self.bytes.get(self.at..self.bytes.len().min(self.at + 12));
            let after = after.unwrap_or_default();
            let ends = after.first().is_none_or(|byte| is_blank(*byte));
            if ends && after.iter().all(|byte| byte.is_ascii() && *byte != 0) {
                return;
            }
        }
    }
}

impl Iterator for Tokens<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        self.skip_blanks();
        let byte = self.peek()?;
        if !is_edge(byte) {
            let word = String::from_utf8_lossy(self.run()).into_owned();
            return Some(number(&word).map_or(Token::Word(word), Token::Number));
        }
        self.at += 1;
        Some(match byte {
            b'/' => Token::Name(self.name()),
            b'(' => Token::Text(self.text()),
            b'[' => Token::Open,
            b']' => Token::Close,
            b'<' if self.doubled(b'<') => Token::Word("<<".to_owned()),
            b'<' => Token::Text(self.hexadecimal()),
            b'>' if self.doubled(b'>') => Token::Word(">>".to_owned()),
            other => Token::Word(char::from(other).to_string()),
        })
    }
}
