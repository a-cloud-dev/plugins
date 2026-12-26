#[derive(Clone, Debug, PartialEq)]
pub enum Term {
    Words(String),
    From(String),
    To(String),
    Cc(String),
    Subject(String),
    Filename(String),
    Label(String),
    In(String),
    Unread,
    Read,
    Starred,
    Muted,
    Snoozed,
    File,
    Labelled,
    After(i64),
    Before(i64),
    NewerThan(i64),
    OlderThan(i64),
    Larger(u64),
    Smaller(u64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    All(Vec<Expr>),
    Any(Vec<Expr>),
    Not(Box<Expr>),
    Is(Term),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Open,
    Close,
    BraceOpen,
    BraceClose,
    Or,
    Not,
    Field(String),
    Word(String),
}

fn tokens(text: &str) -> Vec<Token> {
    let mut found = Vec::new();
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            _ if c.is_whitespace() => {}
            '(' => found.push(Token::Open),
            ')' => found.push(Token::Close),
            '{' => found.push(Token::BraceOpen),
            '}' => found.push(Token::BraceClose),
            '"' => found.push(Token::Word(
                rest.by_ref().take_while(|c| *c != '"').collect(),
            )),
            '-' if rest.peek().is_some_and(|next| !next.is_whitespace()) => found.push(Token::Not),
            _ => {
                let mut word = String::from(c);
                let mut is_field = false;
                while let Some(next) =
                    rest.next_if(|next| !next.is_whitespace() && !"(){}\"".contains(*next))
                {
                    if next == ':' && is_name(&word) {
                        is_field = true;
                        break;
                    }
                    word.push(next);
                }
                found.push(match (is_field, word.as_str()) {
                    (true, _) => Token::Field(word.to_lowercase()),
                    (false, "OR") => Token::Or,
                    (false, "AND") => continue,
                    _ => Token::Word(word),
                });
            }
        }
    }
    found
}

fn is_name(word: &str) -> bool {
    const NAMES: [&str; 22] = [
        "from",
        "to",
        "cc",
        "bcc",
        "subject",
        "filename",
        "label",
        "in",
        "is",
        "has",
        "after",
        "before",
        "newer",
        "older",
        "newer_than",
        "older_than",
        "larger",
        "smaller",
        "size",
        "von",
        "an",
        "betreff",
    ];
    NAMES.contains(&word.to_lowercase().as_str())
}

pub fn day(text: &str) -> Option<i64> {
    let parts: Vec<i64> = text
        .split(['/', '-', '.'])
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [a, b, c] = parts.as_slice() else {
        return None;
    };
    let (year, month, day) = if *a > 31 {
        (*a, *b, *c)
    } else if text.contains('.') {
        (*c, *b, *a)
    } else {
        (*c, *a, *b)
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || !(1900..3000).contains(&year) {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + day_of_era - 719_468
}

fn span(text: &str) -> Option<i64> {
    let unit = text.chars().last()?;
    let count: i64 = text[..text.len() - unit.len_utf8()].parse().ok()?;
    let days = match unit {
        'd' | 't' => 1,
        'w' => 7,
        'm' => 30,
        'y' | 'j' => 365,
        _ => return None,
    };
    count.checked_mul(days * 86_400)
}

fn bytes(text: &str) -> Option<u64> {
    let lower = text.to_lowercase();
    let number = lower.trim_end_matches(['b', 'k', 'm']);
    let count: u64 = number.parse().ok()?;
    let unit = lower[number.len()..].chars().next();
    count.checked_mul(match unit {
        Some('m') => 1024 * 1024,
        Some('k') => 1024,
        _ => 1,
    })
}

fn state(value: &str) -> Option<Term> {
    Some(match value {
        "unread" | "ungelesen" => Term::Unread,
        "read" | "gelesen" => Term::Read,
        "starred" | "markiert" => Term::Starred,
        "muted" => Term::Muted,
        "snoozed" => Term::Snoozed,
        _ => return None,
    })
}

fn term(field: &str, value: &str) -> Expr {
    let lower = value.to_lowercase();
    let found = match field {
        "from" | "von" => Some(Term::From(lower)),
        "to" | "bcc" | "an" => Some(Term::To(lower)),
        "cc" => Some(Term::Cc(lower)),
        "subject" | "betreff" => Some(Term::Subject(lower)),
        "filename" => Some(Term::Filename(lower)),
        "label" => Some(Term::Label(lower)),
        "in" => Some(Term::In(lower)),
        "is" => state(&lower),
        "has" => match lower.as_str() {
            "attachment" | "anhang" => Some(Term::File),
            "userlabels" => Some(Term::Labelled),
            "nouserlabels" => return Expr::Not(Box::new(Expr::Is(Term::Labelled))),
            _ => None,
        },
        "after" | "newer" => day(value).map(Term::After),
        "before" | "older" => day(value).map(Term::Before),
        "newer_than" => span(&lower).map(Term::NewerThan),
        "older_than" => span(&lower).map(Term::OlderThan),
        "larger" | "size" => bytes(value).map(Term::Larger),
        "smaller" => bytes(value).map(Term::Smaller),
        _ => None,
    };
    Expr::Is(found.unwrap_or_else(|| Term::Words(format!("{field}:{}", value.to_lowercase()))))
}

struct Reader {
    tokens: Vec<Token>,
    at: usize,
}

impl Reader {
    fn next(&mut self) -> Option<Token> {
        let found = self.tokens.get(self.at).cloned();
        self.at += 1;
        found
    }

    fn group(&mut self, end: Option<&Token>) -> Expr {
        let mut parts: Vec<Expr> = Vec::new();
        let mut joins = false;
        while let Some(token) = self.next() {
            if Some(&token) == end {
                break;
            }
            if token == Token::Or {
                joins = !parts.is_empty();
                continue;
            }
            let Some(one) = self.one(token) else {
                continue;
            };
            if !joins {
                parts.push(one);
                continue;
            }
            joins = false;
            match parts.pop() {
                Some(Expr::Any(mut all)) => {
                    all.push(one);
                    parts.push(Expr::Any(all));
                }
                Some(before) => parts.push(Expr::Any(vec![before, one])),
                None => parts.push(one),
            }
        }
        Expr::All(parts)
    }

    fn one(&mut self, token: Token) -> Option<Expr> {
        match token {
            Token::Word(word) if word.trim().is_empty() => None,
            Token::Word(word) => Some(Expr::Is(Term::Words(word.trim().to_lowercase()))),
            Token::Not => {
                let next = self.next()?;
                self.one(next).map(|found| Expr::Not(Box::new(found)))
            }
            Token::Open => Some(self.group(Some(&Token::Close))),
            Token::BraceOpen => match self.group(Some(&Token::BraceClose)) {
                Expr::All(parts) => Some(Expr::Any(parts)),
                other => Some(other),
            },
            Token::Field(name) => self.value(&name),
            Token::Close | Token::BraceClose | Token::Or => None,
        }
    }

    fn value(&mut self, name: &str) -> Option<Expr> {
        match self.next()? {
            Token::Word(value) => Some(term(name, value.trim())),
            Token::Open => {
                let inside = self.group(Some(&Token::Close));
                Some(within(name, inside))
            }
            other => self.one(other),
        }
    }
}

fn within(name: &str, inside: Expr) -> Expr {
    let each = |parts: Vec<Expr>| parts.into_iter().map(|one| within(name, one)).collect();
    match inside {
        Expr::All(parts) => Expr::All(each(parts)),
        Expr::Any(parts) => Expr::Any(each(parts)),
        Expr::Not(part) => Expr::Not(Box::new(within(name, *part))),
        Expr::Is(Term::Words(words)) => term(name, &words),
        other => other,
    }
}

pub fn parse(text: &str) -> Expr {
    let mut reader = Reader {
        tokens: tokens(text),
        at: 0,
    };
    let mut found = reader.group(None);
    while reader.at < reader.tokens.len() {
        found = Expr::All(vec![found, reader.group(None)]);
    }
    found
}
