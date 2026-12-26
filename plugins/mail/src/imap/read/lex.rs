const TOKEN_OVERHEAD: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Atom(String),
    Quoted(String),
    Literal(Vec<u8>),
    Upload,
    Open,
    Close,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LexError {
    TooBig,
    Bad(&'static str),
}

#[derive(Debug, PartialEq, Eq)]
pub enum LineEnd {
    Complete,
    Literal { len: usize, synchronising: bool },
}

pub struct Budget {
    pub remaining: usize,
}

impl Budget {
    pub fn charge(&mut self, bytes: usize) -> Result<(), LexError> {
        let cost = bytes.saturating_add(TOKEN_OVERHEAD);
        if cost > self.remaining {
            return Err(LexError::TooBig);
        }
        self.remaining -= cost;
        Ok(())
    }
}

fn is_atom_byte(byte: u8) -> bool {
    byte.is_ascii_graphic() && !matches!(byte, b'(' | b')' | b'"')
}

fn quoted(line: &[u8], start: usize, argument_max: usize) -> Result<(String, usize), LexError> {
    let mut text = Vec::new();
    let mut at = start + 1;
    loop {
        let Some(&byte) = line.get(at) else {
            return Err(LexError::Bad("unterminated quoted string"));
        };
        at += 1;
        match byte {
            b'"' => break,
            b'\\' => match line.get(at) {
                Some(&escaped @ (b'"' | b'\\')) => {
                    text.push(escaped);
                    at += 1;
                }
                _ => return Err(LexError::Bad("invalid escape")),
            },
            0 | b'\r' | b'\n' => return Err(LexError::Bad("control character in string")),
            other => text.push(other),
        }
        if text.len() > argument_max {
            return Err(LexError::TooBig);
        }
    }
    let text = String::from_utf8(text).map_err(|_| LexError::Bad("string is not UTF-8"))?;
    Ok((text, at))
}

fn bracketed(line: &[u8], start: usize, argument_max: usize) -> Result<usize, LexError> {
    let mut at = start + 1;
    loop {
        let Some(&byte) = line.get(at) else {
            return Err(LexError::Bad("unterminated section"));
        };
        match byte {
            b']' => return Ok(at + 1),
            b'"' => at = quoted(line, at, argument_max)?.1,
            0..=0x1f | 0x7f.. => return Err(LexError::Bad("invalid character in section")),
            _ => at += 1,
        }
        if at - start > argument_max {
            return Err(LexError::TooBig);
        }
    }
}

fn atom(line: &[u8], start: usize, argument_max: usize) -> Result<(String, usize), LexError> {
    let mut at = start;
    while let Some(&byte) = line.get(at) {
        if byte == b'[' {
            at = bracketed(line, at, argument_max)?;
        } else if is_atom_byte(byte) {
            at += 1;
        } else if byte == b' ' || byte == b'(' || byte == b')' {
            break;
        } else {
            return Err(LexError::Bad("invalid character"));
        }
        if at - start > argument_max {
            return Err(LexError::TooBig);
        }
    }
    let text = String::from_utf8_lossy(&line[start..at]).into_owned();
    Ok((text, at))
}

fn literal_marker(line: &[u8], start: usize) -> Result<LineEnd, LexError> {
    let rest = &line[start + 1..];
    let (digits, synchronising) = match rest {
        [digits @ .., b'+', b'}'] => (digits, false),
        [digits @ .., b'}'] => (digits, true),
        _ => return Err(LexError::Bad("invalid literal")),
    };
    if digits.is_empty() || digits.len() > 10 || !digits.iter().all(u8::is_ascii_digit) {
        return Err(LexError::Bad("invalid literal size"));
    }
    let len = std::str::from_utf8(digits)
        .ok()
        .and_then(|text| text.parse::<usize>().ok())
        .ok_or(LexError::Bad("invalid literal size"))?;
    Ok(LineEnd::Literal { len, synchronising })
}

pub fn lex_line(
    line: &[u8],
    tokens: &mut Vec<Tok>,
    budget: &mut Budget,
    argument_max: usize,
) -> Result<LineEnd, LexError> {
    let mut at = 0;
    while at < line.len() {
        match line[at] {
            b' ' => at += 1,
            b'(' => {
                budget.charge(0)?;
                tokens.push(Tok::Open);
                at += 1;
            }
            b')' => {
                budget.charge(0)?;
                tokens.push(Tok::Close);
                at += 1;
            }
            b'"' => {
                let (text, next) = quoted(line, at, argument_max)?;
                budget.charge(text.len())?;
                tokens.push(Tok::Quoted(text));
                at = next;
            }
            b'{' => return literal_marker(line, at),
            _ => {
                let (text, next) = atom(line, at, argument_max)?;
                budget.charge(text.len())?;
                tokens.push(Tok::Atom(text));
                at = next;
            }
        }
    }
    Ok(LineEnd::Complete)
}
