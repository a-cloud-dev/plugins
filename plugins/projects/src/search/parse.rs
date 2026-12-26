use super::ast::{Expr, Field, Func, Op, Order, Query, Value};
use super::lex::{Token, tokens};
use super::{MAX_DEPTH, MAX_LIST, MAX_ORDER, QueryError};

mod history;

struct Parser {
    own: Vec<String>,
    tokens: Vec<(Token, usize)>,
    index: usize,
    end: usize,
}

type Parsed<T> = Result<T, QueryError>;

fn is_word(token: Option<&(Token, usize)>, keyword: &str) -> bool {
    matches!(token, Some((Token::Word(w), _)) if w.eq_ignore_ascii_case(keyword))
}

fn member(field: Field, values: Vec<Value>, negate: bool) -> Expr {
    let count = values.len();
    let values: Vec<Value> = values
        .into_iter()
        .filter(|value| *value != Value::Empty)
        .collect();
    if values.len() == count {
        return Expr::In {
            field,
            values,
            negate,
        };
    }
    let empty = Expr::Empty { field, negate };
    if values.is_empty() {
        return empty;
    }
    let named = Box::new(Expr::In {
        field,
        values,
        negate,
    });
    match negate {
        true => Expr::And(named, Box::new(empty)),
        false => Expr::Or(named, Box::new(empty)),
    }
}

impl Parser {
    fn peek(&self) -> Option<&(Token, usize)> {
        self.tokens.get(self.index)
    }

    fn position(&self) -> usize {
        self.peek().map_or(self.end, |(_, p)| *p)
    }

    fn keyword(&mut self, keyword: &str) -> bool {
        let found = is_word(self.peek(), keyword);
        if found {
            self.index += 1;
        }
        found
    }

    fn expect(&mut self, token: &Token, what: (&str, &str)) -> Parsed<()> {
        if self.peek().is_some_and(|(t, _)| t == token) {
            self.index += 1;
            Ok(())
        } else {
            Err(QueryError::new(
                format!("expected {}", what.0),
                format!("{} erwartet", what.1),
                self.position(),
            ))
        }
    }

    fn or(&mut self, depth: usize) -> Parsed<Expr> {
        if depth > MAX_DEPTH {
            return Err(QueryError::new(
                "the query is nested too deeply",
                "Die Abfrage ist zu tief verschachtelt",
                self.position(),
            ));
        }
        let mut left = self.and(depth)?;
        while self.keyword("or") {
            left = Expr::Or(Box::new(left), Box::new(self.and(depth)?));
        }
        Ok(left)
    }

    fn and(&mut self, depth: usize) -> Parsed<Expr> {
        let mut left = self.unary(depth)?;
        while self.keyword("and") {
            left = Expr::And(Box::new(left), Box::new(self.unary(depth)?));
        }
        Ok(left)
    }

    fn unary(&mut self, depth: usize) -> Parsed<Expr> {
        if self.keyword("not") {
            return Ok(Expr::Not(Box::new(self.unary(depth + 1)?)));
        }
        if matches!(self.peek(), Some((Token::Open, _))) {
            self.index += 1;
            let inner = self.or(depth + 1)?;
            self.expect(
                &Token::Close,
                ("closing parenthesis", "Schließende Klammer"),
            )?;
            return Ok(inner);
        }
        self.condition()
    }

    fn own_field(&mut self, name: &str) -> Field {
        let name = name.to_lowercase();
        let known = self.own.iter().position(|held| *held == name);
        Field::Own(known.unwrap_or_else(|| {
            self.own.push(name);
            self.own.len() - 1
        }))
    }

    fn field(&mut self) -> Parsed<Field> {
        let position = self.position();
        match self.peek().cloned() {
            Some((Token::Word(name), _)) | Some((Token::Quoted(name), _)) => {
                self.index += 1;
                Ok(Field::lookup(&name).unwrap_or_else(|| self.own_field(&name)))
            }
            _ => Err(QueryError::new(
                "expected a field name",
                "Feldname erwartet",
                position,
            )),
        }
    }

    fn arguments(&mut self) -> Vec<String> {
        let mut found = Vec::new();
        while let Some((Token::Word(text) | Token::Quoted(text), _)) = self.peek().cloned() {
            self.index += 1;
            found.push(text);
            if !matches!(self.peek(), Some((Token::Comma, _))) {
                break;
            }
            self.index += 1;
        }
        found
    }

    fn value(&mut self) -> Parsed<Value> {
        let position = self.position();
        match self.peek().cloned() {
            Some((Token::Quoted(text), _)) => {
                self.index += 1;
                Ok(Value::Text(text))
            }
            Some((Token::Word(word), _)) => {
                self.index += 1;
                if matches!(self.peek(), Some((Token::Open, _))) {
                    self.index += 1;
                    let arguments = self.arguments();
                    self.expect(
                        &Token::Close,
                        ("closing parenthesis", "Schließende Klammer"),
                    )?;
                    let func = Func::lookup(&word).ok_or_else(|| {
                        QueryError::new(
                            format!("unknown function {word}"),
                            format!("Unbekannte Funktion {word}"),
                            position,
                        )
                    })?;
                    return Ok(Value::Func(func, arguments));
                }
                Ok(Value::Text(word))
            }
            _ => Err(QueryError::new(
                "expected a value",
                "Wert erwartet",
                position,
            )),
        }
    }

    fn calls(&self) -> bool {
        matches!(self.peek(), Some((Token::Word(_), _)))
            && matches!(self.tokens.get(self.index + 1), Some((Token::Open, _)))
    }

    fn list(&mut self) -> Parsed<Vec<Value>> {
        if !matches!(self.peek(), Some((Token::Open, _))) && self.calls() {
            return Ok(vec![self.value()?]);
        }
        self.expect(&Token::Open, ("opening parenthesis", "Öffnende Klammer"))?;
        let mut values = vec![self.held()?];
        while matches!(self.peek(), Some((Token::Comma, _))) {
            self.index += 1;
            values.push(self.held()?);
            if values.len() > MAX_LIST {
                return Err(QueryError::new(
                    "too many values in the list",
                    "Zu viele Werte in der Liste",
                    self.position(),
                ));
            }
        }
        self.expect(
            &Token::Close,
            ("closing parenthesis", "Schließende Klammer"),
        )?;
        Ok(values)
    }

    fn compared(&mut self, field: Field, op: Op, position: usize) -> Parsed<Expr> {
        if is_word(self.peek(), "empty") || is_word(self.peek(), "null") {
            self.index += 1;
            return match op {
                Op::Eq | Op::Ne => Ok(Expr::Empty {
                    field,
                    negate: op == Op::Ne,
                }),
                _ => Err(QueryError::new(
                    "empty only works with = and !=",
                    "empty geht nur mit = und !=",
                    position,
                )),
            };
        }
        Ok(Expr::Cmp {
            field,
            op,
            value: self.value()?,
        })
    }

    fn condition(&mut self) -> Parsed<Expr> {
        let field = self.field()?;
        let position = self.position();
        let op = self.peek().and_then(|(t, _)| operator(t));
        if let Some(op) = op {
            self.index += 1;
            return self.compared(field, op, position);
        }
        if self.keyword("was") {
            return self.was(field);
        }
        if self.keyword("changed") {
            return self.changed(field);
        }
        if self.keyword("in") {
            return Ok(member(field, self.list()?, false));
        }
        if self.keyword("is") {
            let negate = self.keyword("not");
            if self.keyword("empty") || self.keyword("null") {
                return Ok(Expr::Empty { field, negate });
            }
            return Err(QueryError::new(
                "expected empty",
                "empty erwartet",
                self.position(),
            ));
        }
        if is_word(self.peek(), "not") && is_word(self.tokens.get(self.index + 1), "in") {
            self.index += 2;
            return Ok(member(field, self.list()?, true));
        }
        Err(QueryError::new(
            "expected an operator",
            "Operator erwartet",
            self.position(),
        ))
    }

    fn order(&mut self) -> Parsed<Vec<Order>> {
        let mut order = Vec::new();
        if !self.keyword("order") {
            return Ok(order);
        }
        if !self.keyword("by") {
            return Err(QueryError::new(
                "expected by",
                "by erwartet",
                self.position(),
            ));
        }
        loop {
            let field = self.field()?;
            let descending = if self.keyword("desc") {
                true
            } else {
                self.keyword("asc");
                false
            };
            order.push(Order { field, descending });
            if order.len() > MAX_ORDER {
                return Err(QueryError::new(
                    "too many sort fields",
                    "Zu viele Sortierfelder",
                    self.position(),
                ));
            }
            if matches!(self.peek(), Some((Token::Comma, _))) {
                self.index += 1;
            } else {
                return Ok(order);
            }
        }
    }
}

pub fn parse(source: &str) -> Result<Query, QueryError> {
    read(source).map_err(|error| error.seen_in(source))
}

fn read(source: &str) -> Result<Query, QueryError> {
    let tokens = tokens(source)?;
    let mut parser = Parser {
        own: Vec::new(),
        tokens,
        index: 0,
        end: source.len(),
    };
    let filter = if parser.peek().is_none() || is_word(parser.peek(), "order") {
        None
    } else {
        Some(parser.or(0)?)
    };
    let order = parser.order()?;
    if parser.peek().is_some() {
        return Err(QueryError::new(
            "unexpected input",
            "Unerwartete Eingabe",
            parser.position(),
        ));
    }
    let own = parser.own;
    Ok(Query { own, filter, order })
}

fn operator(token: &Token) -> Option<Op> {
    Some(match token {
        Token::Eq => Op::Eq,
        Token::Ne => Op::Ne,
        Token::Tilde => Op::Contains,
        Token::NotTilde => Op::NotContains,
        Token::Gt => Op::Gt,
        Token::Lt => Op::Lt,
        Token::Ge => Op::Ge,
        Token::Le => Op::Le,
        _ => return None,
    })
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
