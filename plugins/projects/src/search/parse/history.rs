use super::super::ast::{Expr, Field, Value, When};
use super::super::lex::Token;
use super::{Parsed, Parser};

impl Parser {
    pub fn held(&mut self) -> Parsed<Value> {
        if self.keyword("empty") || self.keyword("null") {
            return Ok(Value::Empty);
        }
        self.value()
    }

    fn one_or_more(&mut self) -> Parsed<Vec<Value>> {
        if matches!(self.peek(), Some((Token::Open, _))) {
            return self.list();
        }
        Ok(vec![self.held()?])
    }

    fn when(&mut self) -> Parsed<When> {
        let mut when = When::default();
        loop {
            if self.keyword("after") {
                when.from = Some((self.value()?, false));
            } else if self.keyword("before") {
                when.until = Some((self.value()?, false));
            } else if self.keyword("on") {
                let day = self.value()?;
                when.from = Some((day.clone(), true));
                when.until = Some((day, true));
            } else if self.keyword("during") {
                let mut days = self.list()?.into_iter();
                when.from = days.next().map(|day| (day, true));
                when.until = days.next().map(|day| (day, true));
            } else if self.keyword("by") {
                when.by = self.one_or_more()?;
            } else {
                return Ok(when);
            }
        }
    }

    pub fn was(&mut self, field: Field) -> Parsed<Expr> {
        let negate = self.keyword("not");
        let values = match self.keyword("in") {
            true => self.list()?,
            false => vec![self.held()?],
        };
        Ok(Expr::Was {
            field,
            values,
            negate,
            when: self.when()?,
        })
    }

    pub fn changed(&mut self, field: Field) -> Parsed<Expr> {
        let (mut from, mut to) = (Vec::new(), Vec::new());
        loop {
            if self.keyword("from") {
                from = self.one_or_more()?;
            } else if self.keyword("to") {
                to = self.one_or_more()?;
            } else {
                break;
            }
        }
        Ok(Expr::Changed {
            field,
            from,
            to,
            when: self.when()?,
        })
    }
}
