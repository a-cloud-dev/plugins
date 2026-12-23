use super::{MAX_QUERY_CHARS, MAX_TOKENS, QueryError};

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Word(String),
    Quoted(String),
    Eq,
    Ne,
    Tilde,
    NotTilde,
    Gt,
    Lt,
    Ge,
    Le,
    Open,
    Close,
    Comma,
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '+' | '.' | '@' | ':')
}

fn quoted(
    chars: &[(usize, char)],
    start: usize,
    quote: char,
) -> Result<(String, usize), QueryError> {
    let mut text = String::new();
    let mut index = start + 1;
    while let Some((_, c)) = chars.get(index) {
        match c {
            '\\' => {
                let (_, next) = chars.get(index + 1).ok_or_else(|| {
                    QueryError::new(
                        "unfinished string",
                        "Die Zeichenkette ist nicht beendet",
                        start,
                    )
                })?;
                text.push(*next);
                index += 2;
            }
            c if *c == quote => return Ok((text, index + 1)),
            c => {
                text.push(*c);
                index += 1;
            }
        }
    }
    Err(QueryError::new(
        "unfinished string",
        "Die Zeichenkette ist nicht beendet",
        start,
    ))
}

fn symbol(c: char, next: Option<char>) -> Option<(Token, usize)> {
    Some(match c {
        '(' => (Token::Open, 1),
        ')' => (Token::Close, 1),
        ',' => (Token::Comma, 1),
        '=' => (Token::Eq, 1),
        '~' => (Token::Tilde, 1),
        '!' if next == Some('=') => (Token::Ne, 2),
        '!' if next == Some('~') => (Token::NotTilde, 2),
        '>' if next == Some('=') => (Token::Ge, 2),
        '<' if next == Some('=') => (Token::Le, 2),
        '>' => (Token::Gt, 1),
        '<' => (Token::Lt, 1),
        _ => return None,
    })
}

pub fn tokens(source: &str) -> Result<Vec<(Token, usize)>, QueryError> {
    if source.chars().count() > MAX_QUERY_CHARS {
        return Err(QueryError::new(
            "the query is too long",
            "Die Abfrage ist zu lang",
            MAX_QUERY_CHARS,
        ));
    }
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let mut out = Vec::new();
    let mut index = 0;
    while let Some(&(position, c)) = chars.get(index) {
        if out.len() > MAX_TOKENS {
            return Err(QueryError::new(
                "the query is too complex",
                "Die Abfrage ist zu komplex",
                position,
            ));
        }
        if c.is_whitespace() {
            index += 1;
            continue;
        }
        if let Some((token, width)) = symbol(c, chars.get(index + 1).map(|(_, n)| *n)) {
            out.push((token, position));
            index += width;
            continue;
        }
        match c {
            '"' | '\'' => {
                let (text, end) = quoted(&chars, index, c)?;
                out.push((Token::Quoted(text), position));
                index = end;
            }
            c if word_char(c) => {
                let mut end = index;
                while chars.get(end).is_some_and(|(_, c)| word_char(*c)) {
                    end += 1;
                }
                let word: String = chars[index..end].iter().map(|(_, c)| *c).collect();
                out.push((Token::Word(word), position));
                index = end;
            }
            other => {
                return Err(QueryError::new(
                    format!("unexpected character {other}"),
                    format!("Unerwartetes Zeichen {other}"),
                    position,
                ));
            }
        }
    }
    Ok(out)
}
