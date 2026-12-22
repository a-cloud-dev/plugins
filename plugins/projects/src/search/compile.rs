use acloud::serde_json::{Value as Json, json};

use super::QueryError;
use super::ast::{Expr, Field, Op, Query, Value};
use crate::dates;

mod leaf;

const MAX_CLAUSES: usize = 64;

type Clauses = Vec<Vec<Json>>;

fn complex() -> QueryError {
    QueryError::new("the query is too complex", "Die Abfrage ist zu komplex", 0)
}

fn cross(left: Clauses, right: Clauses) -> Result<Clauses, QueryError> {
    if left.len() * right.len() > MAX_CLAUSES {
        return Err(complex());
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

fn either(mut left: Clauses, right: Clauses) -> Result<Clauses, QueryError> {
    if left.len() + right.len() > MAX_CLAUSES {
        return Err(complex());
    }
    left.extend(right);
    Ok(left)
}

struct Compiler {
    now: i64,
}

impl Compiler {
    fn clauses(&self, expr: &Expr, negated: bool) -> Result<Clauses, QueryError> {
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
            Expr::Cmp { field, op, value } => self.compare(*field, *op, value, negated),
            Expr::In {
                field,
                values,
                negate,
            } => {
                let leaf = leaf::equal(*field, values, self.now)?;
                Ok(one(leaf, negated != *negate))
            }
            Expr::Empty { field, negate } => Ok(one(leaf::empty(*field)?, negated != *negate)),
        }
    }

    fn compare(
        &self,
        field: Field,
        op: Op,
        value: &Value,
        negated: bool,
    ) -> Result<Clauses, QueryError> {
        let values = std::slice::from_ref(value);
        Ok(match op {
            Op::Eq => one(leaf::equal(field, values, self.now)?, negated),
            Op::Ne => one(leaf::equal(field, values, self.now)?, !negated),
            Op::Contains => one(leaf::contains(field, values)?, negated),
            Op::NotContains => one(leaf::contains(field, values)?, !negated),
            Op::Gt | Op::Lt | Op::Ge | Op::Le => {
                one(leaf::ordered(field, op, value, self.now)?, negated)
            }
        })
    }
}

fn one(mut leaf: Json, negated: bool) -> Clauses {
    leaf["neg"] = json!(negated);
    vec![vec![leaf]]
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
    pub clauses: Json,
    pub order: Json,
    pub sorts_by_assignee: bool,
}

pub fn compile(query: &Query) -> Result<Compiled, QueryError> {
    let compiler = Compiler { now: dates::now() };
    let clauses = match &query.filter {
        Some(filter) => compiler.clauses(filter, false)?,
        None => vec![Vec::new()],
    };
    let mut order = Vec::new();
    for item in &query.order {
        let direction = if item.descending { "desc" } else { "asc" };
        order.push(json!([sort_name(item.field)?, direction]));
    }
    Ok(Compiled {
        clauses: json!(clauses),
        sorts_by_assignee: query.order.iter().any(|o| o.field == Field::Assignee),
        order: json!(order),
    })
}
