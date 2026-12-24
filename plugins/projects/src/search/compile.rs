use acloud::prelude::*;
use acloud::serde_json::{Value as Json, json};

use super::QueryError;
use super::ast::{Expr, Field, Op, Query};
use crate::access::Visible;
use crate::dates;

mod atom;
mod code;
mod empties;
mod history;
mod keys;
mod leaf;
mod own;
mod scope;

use atom::Atom;
pub use atom::Clause;
use history::History;
use leaf::Leaf;
use own::Own;
use scope::Scope;

const MAX_CLAUSES: usize = 64;

type Clauses = Vec<Vec<Atom>>;

fn complex() -> QueryError {
    QueryError::new("the query is too complex", "Die Abfrage ist zu komplex", 0)
}

fn one(atom: Atom) -> Clauses {
    vec![vec![atom]]
}

fn cross(left: Clauses, right: Clauses) -> Result<Clauses> {
    if left.len() * right.len() > MAX_CLAUSES {
        return Err(complex().into());
    }
    Ok(left
        .iter()
        .flat_map(|a| {
            right
                .iter()
                .map(move |b| a.iter().chain(b).cloned().collect())
        })
        .collect())
}

fn joined(clauses: &mut Clauses, clause: Vec<Atom>) {
    if let [Atom::In(slot, set)] = clause.as_slice() {
        for held in clauses.iter_mut() {
            if let [Atom::In(same, values)] = held.as_mut_slice()
                && same == slot
            {
                values.extend(set.iter().cloned());
                return;
            }
        }
    }
    clauses.push(clause);
}

fn either(mut left: Clauses, right: Clauses) -> Result<Clauses> {
    for clause in right {
        joined(&mut left, clause);
    }
    if left.len() > MAX_CLAUSES {
        return Err(complex().into());
    }
    Ok(left)
}

struct Compiler<'a> {
    scope: Scope<'a>,
    now: i64,
    own: &'a [String],
}

impl Compiler<'_> {
    fn leaf(&self, negated: bool) -> Leaf<'_> {
        Leaf {
            scope: &self.scope,
            now: self.now,
            negated,
            own: self.own,
        }
    }

    fn history(&self) -> History<'_> {
        History {
            scope: &self.scope,
            now: self.now,
        }
    }

    fn clauses(&self, expr: &Expr, negated: bool) -> Result<Clauses> {
        match expr {
            Expr::And(a, b) if negated => {
                either(self.clauses(a, negated)?, self.clauses(b, negated)?)
            }
            Expr::And(a, b) => cross(self.clauses(a, negated)?, self.clauses(b, negated)?),
            Expr::Or(a, b) if negated => {
                cross(self.clauses(a, negated)?, self.clauses(b, negated)?)
            }
            Expr::Or(a, b) => either(self.clauses(a, negated)?, self.clauses(b, negated)?),
            Expr::Not(inner) => self.clauses(inner, !negated),
            Expr::Cmp { field, op, value } => {
                let values = std::slice::from_ref(value);
                match op {
                    Op::Eq => self.leaf(negated).equal(*field, values),
                    Op::Ne => self.leaf(!negated).equal(*field, values),
                    Op::Contains => self.leaf(negated).contains(*field, values),
                    Op::NotContains => self.leaf(!negated).contains(*field, values),
                    Op::Gt | Op::Lt | Op::Ge | Op::Le => {
                        self.leaf(negated).ordered(*field, *op, value)
                    }
                }
            }
            Expr::In {
                field,
                values,
                negate,
            } => self.leaf(negated != *negate).equal(*field, values),
            Expr::Empty { field, negate } => self.leaf(negated != *negate).empty(*field),
            Expr::Was {
                field,
                values,
                negate,
                when,
            } => {
                let found = self.history().was(*field, values, when)?;
                let ids = found.ids.iter().map(i64::to_string).collect();
                let negated = (negated != *negate) != found.others;
                Ok(self.leaf(negated).set("id", ids))
            }
            Expr::Changed {
                field,
                from,
                to,
                when,
            } => {
                let found = self.history().changed(*field, (from, to), when)?;
                Ok(self.leaf(negated).set("id", found))
            }
        }
    }
}

fn sort_name(field: Field) -> Result<&'static str, QueryError> {
    Ok(match field {
        Field::Priority => "priority",
        Field::Created => "created",
        Field::Updated => "updated",
        Field::Resolved => "resolved",
        Field::Due => "due",
        Field::Start => "start",
        Field::Key => "key",
        Field::Summary => "summary",
        Field::Assignee => "assignee",
        Field::Points => "points",
        Field::Rank => "rank",
        Field::Status => "status",
        Field::Type => "type",
        _ => {
            return Err(QueryError::new(
                "this field cannot be used to sort",
                "Nach diesem Feld kann nicht sortiert werden",
                0,
            ));
        }
    })
}

pub struct Compiled {
    pub clauses: Vec<Clause>,
    pub order: Json,
    pub sorts_by_assignee: bool,
}

pub fn compile(query: &Query, visible: &Visible) -> Result<Compiled> {
    let compiler = Compiler {
        scope: Scope::new(visible),
        now: dates::now(),
        own: &query.own,
    };
    let clauses = match &query.filter {
        Some(filter) => compiler.clauses(filter, false)?,
        None => vec![Vec::new()],
    };
    let mut order = Vec::new();
    for item in &query.order {
        let direction = if item.descending { "desc" } else { "asc" };
        order.push(match item.field {
            Field::Own(at) => {
                let field = Own::find(&compiler.scope, &query.own[at])?;
                json!(["own", direction, field.parameter().0])
            }
            field => json!([sort_name(field)?, direction]),
        });
    }
    Ok(Compiled {
        clauses: clauses
            .into_iter()
            .map(Clause::of)
            .filter(|clause| !clause.impossible)
            .collect(),
        sorts_by_assignee: query.order.iter().any(|o| o.field == Field::Assignee),
        order: json!(order),
    })
}
