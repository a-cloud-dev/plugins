use crate::folded::folded;

const DEEPEST: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Word(String),
    Field {
        name: String,
        value: String,
        is_quoted: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tree {
    One(Part),
    Not(Box<Self>),
    All(Vec<Self>),
    Any(Vec<Self>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Open,
    Close,
    Not,
    Or,
    And,
    One(Part),
}

struct Reader<'a> {
    rest: &'a str,
    is_field: &'a dyn Fn(&str) -> bool,
    depth: usize,
}

fn quoted(rest: &str) -> Option<(&str, &str)> {
    let inner = rest.strip_prefix('"')?;
    Some(inner.split_once('"').unwrap_or((inner, "")))
}

fn end_of(rest: &str, depth: usize) -> usize {
    let word = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let word = &rest[..word];
    let count = |sign: char| word.chars().filter(|one| *one == sign).count();
    let closing = word.len() - word.trim_end_matches(')').len();
    let spare = count(')').saturating_sub(count('('));
    word.len() - closing.min(spare).min(depth)
}

impl Reader<'_> {
    fn token(&mut self) -> Option<Token> {
        self.rest = self.rest.trim_start();
        let sign = self.rest.chars().next()?;
        let token = match sign {
            '(' => Some(Token::Open),
            ')' => Some(Token::Close),
            '-' => Some(Token::Not),
            '|' => Some(Token::Or),
            _ => None,
        };
        if let Some(token) = token {
            self.rest = &self.rest[1..];
            match token {
                Token::Open => self.depth += 1,
                Token::Close => self.depth = self.depth.saturating_sub(1),
                _ => {}
            }
            return Some(token);
        }
        Some(self.one())
    }

    fn one(&mut self) -> Token {
        if let Some((phrase, after)) = quoted(self.rest) {
            self.rest = after;
            if after.starts_with(':') && (self.is_field)(phrase) {
                self.rest = &after[1..];
                return self.field(phrase);
            }
            return Token::One(Part::Word(folded(phrase)));
        }
        let end = end_of(self.rest, self.depth);
        let word = &self.rest[..end];
        if let Some((name, _)) = word.split_once(':')
            && (self.is_field)(name)
        {
            self.rest = &self.rest[name.len() + 1..];
            return self.field(name);
        }
        self.rest = &self.rest[end..];
        match word {
            "NOT" | "NICHT" => return Token::Not,
            "AND" | "UND" | "&&" => return Token::And,
            _ => {}
        }
        match folded(word).as_str() {
            "or" | "oder" | "||" => Token::Or,
            plain => Token::One(Part::Word(plain.trim_matches('"').to_owned())),
        }
    }

    fn field(&mut self, name: &str) -> Token {
        let is_quoted = self.rest.starts_with('"');
        let value = if let Some((value, after)) = quoted(self.rest) {
            self.rest = after;
            value.to_owned()
        } else if let Some((value, after)) = self
            .rest
            .strip_prefix('[')
            .and_then(|rest| rest.split_once(']'))
        {
            self.rest = after;
            value.to_lowercase().replacen(" to ", "..", 1)
        } else {
            let end = end_of(self.rest, self.depth);
            let (value, after) = self.rest.split_at(end);
            self.rest = after;
            value.to_owned()
        };
        Token::One(Part::Field {
            name: name.to_owned(),
            value: value.trim().to_owned(),
            is_quoted,
        })
    }
}

fn is_blank(part: &Part) -> bool {
    match part {
        Part::Word(word) => word.is_empty(),
        Part::Field { value, .. } => value.is_empty(),
    }
}

fn joined(mut parts: Vec<Tree>, whole: fn(Vec<Tree>) -> Tree) -> Option<Tree> {
    match parts.len() {
        0 => None,
        1 => parts.pop(),
        _ => Some(whole(parts)),
    }
}

fn any(tokens: &mut std::vec::IntoIter<Token>, deep: usize) -> Option<Tree> {
    let mut ways = Vec::new();
    let mut all = Vec::new();
    let mut is_not = false;
    while let Some(token) = tokens.next() {
        let one = match token {
            Token::Close if deep > 0 => break,
            Token::Close | Token::And => continue,
            Token::Not => {
                is_not = true;
                continue;
            }
            Token::Or => {
                ways.extend(joined(std::mem::take(&mut all), Tree::All));
                is_not = false;
                continue;
            }
            Token::Open if deep < DEEPEST => any(tokens, deep + 1),
            Token::Open => None,
            Token::One(part) => (!is_blank(&part)).then_some(Tree::One(part)),
        };
        all.extend(one.map(|one| {
            if is_not {
                Tree::Not(Box::new(one))
            } else {
                one
            }
        }));
        is_not = false;
    }
    ways.extend(joined(all, Tree::All));
    joined(ways, Tree::Any)
}

pub fn tree(text: &str, is_field: &dyn Fn(&str) -> bool) -> Option<Tree> {
    let mut reader = Reader {
        rest: text,
        is_field,
        depth: 0,
    };
    let tokens: Vec<Token> = std::iter::from_fn(|| reader.token()).collect();
    any(&mut tokens.into_iter(), 0)
}

#[cfg(test)]
mod tests {
    use super::{Part, Tree, tree};

    fn shown(tree: &Tree) -> String {
        let list = |parts: &[Tree], sign: &str| {
            let parts: Vec<String> = parts.iter().map(shown).collect();
            format!("({})", parts.join(sign))
        };
        match tree {
            Tree::One(Part::Word(word)) => word.clone(),
            Tree::One(Part::Field { name, value, .. }) => format!("{name}={value}"),
            Tree::Not(one) => format!("!{}", shown(one)),
            Tree::All(parts) => list(parts, " & "),
            Tree::Any(parts) => list(parts, " | "),
        }
    }

    fn read(text: &str) -> String {
        let is_field = |name: &str| matches!(name, "absender" | "Zähler Nr" | "created");
        tree(text, &is_field).map_or(String::new(), |tree| shown(&tree))
    }

    #[test]
    fn words_phrases_and_signs_become_a_tree() {
        for (text, wanted) in [
            (
                "  Süßmilch \"Am Grünen Weg\"",
                "(sussmilch & am grunen weg)",
            ),
            ("Strom -Mahnung", "(strom & !mahnung)"),
            ("Strom oder Gas", "(strom | gas)"),
            ("Strom OR Gas 2025", "(strom | (gas & 2025))"),
            ("(Strom oder Gas) 2025", "((strom | gas) & 2025)"),
            (
                "-(Strom oder Gas) NICHT Wasser",
                "(!(strom | gas) & !wasser)",
            ),
            ("Strom UND Gas", "(strom & gas)"),
            ("\"oder\" Strom", "(oder & strom)"),
            ("nicht bezahlt", "(nicht & bezahlt)"),
        ] {
            assert_eq!(read(text), wanted, "{text}");
        }
    }

    #[test]
    fn words_quotes_and_what_is_left_out_are_told_apart() {
        for (text, wanted) in [
            (
                "  Süßmilch \"Am Grünen Weg\" -Mahnung -\"zweite Rate\" \"offen",
                "(sussmilch & am grunen weg & !mahnung & !zweite rate & offen)",
            ),
            (" - \"\" ", ""),
        ] {
            assert_eq!(read(text), wanted, "{text}");
        }
    }

    #[test]
    fn only_known_names_before_a_colon_are_fields() {
        for (text, wanted) in [
            ("absender:Stadtwerke", "absender=Stadtwerke"),
            ("(absender:\"A und B\" oder x)", "(absender=A und B | x)"),
            ("-absender:leer", "!absender=leer"),
            ("\"Zähler Nr\":5..7", "Zähler Nr=5..7"),
            ("created:[2024 TO 2025]", "created=2024..2025"),
            ("https://example.org 12:30", "(https://example.org & 12:30)"),
            ("absender:", ""),
        ] {
            assert_eq!(read(text), wanted, "{text}");
        }
    }

    #[test]
    fn what_is_left_open_or_empty_breaks_nothing() {
        for (text, wanted) in [
            ("", ""),
            (" - \"\" () ", ""),
            ("oder Strom oder", "strom"),
            ("(Strom", "strom"),
            ("Strom) Gas", "(strom) & gas)"),
            ("Scan(2) \"offen", "(scan(2) & offen)"),
            ("((((((((((a))))))))))", "a"),
        ] {
            assert_eq!(read(text), wanted, "{text}");
        }
    }
}
