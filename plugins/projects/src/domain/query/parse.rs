use super::ast::{Expr, Field, Func, Op, Order, Query, Value};
use super::lex::{Token, tokens};
use super::{MAX_DEPTH, MAX_LIST, MAX_ORDER, QueryError};

struct Parser {
    tokens: Vec<(Token, usize)>,
    index: usize,
    end: usize,
}

type Parsed<T> = Result<T, QueryError>;

fn is_word(token: Option<&(Token, usize)>, keyword: &str) -> bool {
    matches!(token, Some((Token::Word(w), _)) if w.eq_ignore_ascii_case(keyword))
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

    fn expect(&mut self, token: &Token, what: &str) -> Parsed<()> {
        if self.peek().is_some_and(|(t, _)| t == token) {
            self.index += 1;
            Ok(())
        } else {
            Err(QueryError::new(format!("expected {what}"), self.position()))
        }
    }

    fn or(&mut self, depth: usize) -> Parsed<Expr> {
        if depth > MAX_DEPTH {
            return Err(QueryError::new(
                "the query is nested too deeply",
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
            self.expect(&Token::Close, "a closing parenthesis")?;
            return Ok(inner);
        }
        self.condition()
    }

    fn field(&mut self) -> Parsed<Field> {
        let position = self.position();
        match self.peek() {
            Some((Token::Word(name), _)) | Some((Token::Quoted(name), _)) => {
                let field = Field::lookup(name)
                    .ok_or_else(|| QueryError::new(format!("unknown field {name}"), position))?;
                self.index += 1;
                Ok(field)
            }
            _ => Err(QueryError::new("expected a field name", position)),
        }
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
                    self.expect(&Token::Close, "a closing parenthesis")?;
                    let func = Func::lookup(&word).ok_or_else(|| {
                        QueryError::new(format!("unknown function {word}"), position)
                    })?;
                    return Ok(Value::Func(func));
                }
                Ok(Value::Text(word))
            }
            _ => Err(QueryError::new("expected a value", position)),
        }
    }

    fn list(&mut self) -> Parsed<Vec<Value>> {
        self.expect(&Token::Open, "an opening parenthesis")?;
        let mut values = vec![self.value()?];
        while matches!(self.peek(), Some((Token::Comma, _))) {
            self.index += 1;
            values.push(self.value()?);
            if values.len() > MAX_LIST {
                return Err(QueryError::new(
                    "too many values in the list",
                    self.position(),
                ));
            }
        }
        self.expect(&Token::Close, "a closing parenthesis")?;
        Ok(values)
    }

    fn condition(&mut self) -> Parsed<Expr> {
        let field = self.field()?;
        let position = self.position();
        let op = match self.peek().map(|(t, _)| t.clone()) {
            Some(Token::Eq) => Some(Op::Eq),
            Some(Token::Ne) => Some(Op::Ne),
            Some(Token::Tilde) => Some(Op::Contains),
            Some(Token::NotTilde) => Some(Op::NotContains),
            Some(Token::Gt) => Some(Op::Gt),
            Some(Token::Lt) => Some(Op::Lt),
            Some(Token::Ge) => Some(Op::Ge),
            Some(Token::Le) => Some(Op::Le),
            _ => None,
        };
        if let Some(op) = op {
            self.index += 1;
            if is_word(self.peek(), "empty") || is_word(self.peek(), "null") {
                self.index += 1;
                return match op {
                    Op::Eq => Ok(Expr::Empty {
                        field,
                        negate: false,
                    }),
                    Op::Ne => Ok(Expr::Empty {
                        field,
                        negate: true,
                    }),
                    _ => Err(QueryError::new("empty only works with = and !=", position)),
                };
            }
            return Ok(Expr::Cmp {
                field,
                op,
                value: self.value()?,
            });
        }
        if self.keyword("in") {
            return Ok(Expr::In {
                field,
                values: self.list()?,
                negate: false,
            });
        }
        if self.keyword("is") {
            let negate = self.keyword("not");
            if self.keyword("empty") || self.keyword("null") {
                return Ok(Expr::Empty { field, negate });
            }
            return Err(QueryError::new("expected empty", self.position()));
        }
        if is_word(self.peek(), "not") && is_word(self.tokens.get(self.index + 1), "in") {
            self.index += 2;
            return Ok(Expr::In {
                field,
                values: self.list()?,
                negate: true,
            });
        }
        Err(QueryError::new("expected an operator", self.position()))
    }

    fn order(&mut self) -> Parsed<Vec<Order>> {
        let mut order = Vec::new();
        if !self.keyword("order") {
            return Ok(order);
        }
        if !self.keyword("by") {
            return Err(QueryError::new("expected by", self.position()));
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
                return Err(QueryError::new("too many sort fields", self.position()));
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
    let tokens = tokens(source)?;
    let mut parser = Parser {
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
        return Err(QueryError::new("unexpected input", parser.position()));
    }
    Ok(Query { filter, order })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typical_query_parses_with_order() {
        let query = parse(
            "project = WEB AND status != Done AND assignee = currentUser() ORDER BY priority DESC",
        )
        .unwrap();
        assert!(query.filter.is_some());
        assert_eq!(
            query.order,
            vec![Order {
                field: Field::Priority,
                descending: true
            }]
        );
    }

    #[test]
    fn lists_empty_and_negation_parse() {
        assert!(
            parse(
                "status in (\"To Do\", 'In Progress') and labels is not empty or not (due < -7d)"
            )
            .is_ok()
        );
        assert!(parse("assignee = EMPTY").is_ok());
        assert!(parse("").unwrap().filter.is_none());
    }

    #[test]
    fn malformed_input_is_refused_with_a_position() {
        for bad in [
            "project =",
            "status ==",
            "foo = 1",
            "status = 'x",
            "(status = Done",
            "status in ()",
            "order priority",
            "a; DROP TABLE users",
            "status = Done garbage",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn limits_hold() {
        assert!(parse(&"a".repeat(3000)).is_err());
        let deep = format!("{}status = Done{}", "(".repeat(40), ")".repeat(40));
        assert!(parse(&deep).is_err());
        let many = format!("status in ({})", vec!["x"; 150].join(","));
        assert!(parse(&many).is_err());
        let long = vec!["status = Done"; 400].join(" or ");
        assert!(parse(&long).is_err());
    }
}
