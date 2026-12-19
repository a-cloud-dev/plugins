use sqlx::{Postgres, QueryBuilder};

use super::QueryError;
use super::ast::{Expr, Field, Func, Op, Order, Value};
use super::fields::{category_of, date_text, day_seconds, moment, priority_of, text_of};

pub struct Context {
    pub user: i64,
    pub now: i64,
}

type Out<'a> = QueryBuilder<'a, Postgres>;
type Done = Result<(), QueryError>;

pub fn write_where(out: &mut Out<'_>, expr: &Expr, ctx: &Context) -> Done {
    match expr {
        Expr::And(a, b) | Expr::Or(a, b) => {
            out.push("(");
            write_where(out, a, ctx)?;
            out.push(if matches!(expr, Expr::And(..)) {
                ") AND ("
            } else {
                ") OR ("
            });
            write_where(out, b, ctx)?;
            out.push(")");
            Ok(())
        }
        Expr::Not(inner) => {
            out.push("NOT COALESCE((");
            write_where(out, inner, ctx)?;
            out.push("), FALSE)");
            Ok(())
        }
        Expr::Cmp { field, op, value } => compare(out, *field, *op, value, ctx),
        Expr::In {
            field,
            values,
            negate,
        } => {
            out.push(if *negate {
                "NOT COALESCE(("
            } else {
                "COALESCE(("
            });
            for (index, value) in values.iter().enumerate() {
                out.push(if index == 0 { "(" } else { ") OR (" });
                compare(out, *field, Op::Eq, value, ctx)?;
            }
            out.push(")), FALSE)");
            Ok(())
        }
        Expr::Empty { field, negate } => empty(out, *field, *negate),
    }
}

fn compare(out: &mut Out<'_>, field: Field, op: Op, value: &Value, ctx: &Context) -> Done {
    match op {
        Op::Eq => equal(out, field, value, ctx),
        Op::Ne => negated(out, |out| equal(out, field, value, ctx)),
        Op::Contains => contains(out, field, value),
        Op::NotContains => negated(out, |out| contains(out, field, value)),
        Op::Gt | Op::Lt | Op::Ge | Op::Le => ordered(out, field, op, value, ctx),
    }
}

fn negated(out: &mut Out<'_>, inner: impl FnOnce(&mut Out<'_>) -> Done) -> Done {
    out.push("NOT COALESCE((");
    inner(out)?;
    out.push("), FALSE)");
    Ok(())
}

fn symbol(op: Op) -> &'static str {
    match op {
        Op::Gt => ">",
        Op::Lt => "<",
        Op::Ge => ">=",
        _ => "<=",
    }
}

fn by_name(out: &mut Out<'_>, column: &str, table: &str, name: &str) {
    out.push(format!(
        "{column} IN (SELECT id FROM {table} WHERE lower(name) = lower("
    ));
    out.push_bind(name.to_owned());
    out.push("))");
}

fn person(out: &mut Out<'_>, column: &str, value: &Value, ctx: &Context) -> Done {
    if matches!(value, Value::Func(Func::CurrentUser)) {
        out.push(format!("{column} = "));
        out.push_bind(ctx.user);
        return Ok(());
    }
    let name = text_of(value)?.to_owned();
    out.push(format!(
        "{column} IN (SELECT id FROM users WHERE lower(username) = lower("
    ));
    out.push_bind(name.clone());
    out.push(") OR lower(display_name) = lower(");
    out.push_bind(name);
    out.push("))");
    Ok(())
}

fn equal(out: &mut Out<'_>, field: Field, value: &Value, ctx: &Context) -> Done {
    match field {
        Field::Assignee => person(out, "i.assignee_id", value, ctx),
        Field::Reporter => person(out, "i.reporter_id", value, ctx),
        Field::Watcher => {
            out.push("EXISTS (SELECT 1 FROM issue_watchers w WHERE w.issue_id = i.id AND ");
            person(out, "w.user_id", value, ctx)?;
            out.push(")");
            Ok(())
        }
        Field::Sprint if matches!(value, Value::Func(Func::OpenSprints)) => {
            out.push("i.sprint_id IN (SELECT id FROM sprints WHERE state = 'active')");
            Ok(())
        }
        Field::Text | Field::Summary | Field::Description => contains(out, field, value),
        Field::Created | Field::Updated | Field::Resolved => {
            let start = moment(value, ctx.now)?;
            let column = date_column(field);
            let start = start.div_euclid(day_seconds()) * day_seconds();
            out.push(format!("({column} >= "));
            out.push_bind(start);
            out.push(format!(" AND {column} < "));
            out.push_bind(start + day_seconds());
            out.push(")");
            Ok(())
        }
        Field::Due | Field::Start => {
            let column = if field == Field::Due {
                "i.due_date"
            } else {
                "i.start_date"
            };
            out.push(format!("{column} = "));
            out.push_bind(date_text(moment(value, ctx.now)?));
            Ok(())
        }
        Field::Priority => {
            out.push("i.priority = ");
            out.push_bind(priority_of(text_of(value)?)?);
            Ok(())
        }
        Field::Points => {
            out.push("i.points = ");
            out.push_bind(points_of(value)?);
            Ok(())
        }
        other => equal_text(out, other, text_of(value)?),
    }
}

fn points_of(value: &Value) -> Result<f64, QueryError> {
    text_of(value)?
        .parse::<f64>()
        .ok()
        .filter(|p| p.is_finite())
        .ok_or_else(|| QueryError::new("points must be a number", 0))
}

fn date_column(field: Field) -> &'static str {
    match field {
        Field::Created => "i.created_at",
        Field::Updated => "i.updated_at",
        _ => "i.resolved_at",
    }
}

fn equal_text(out: &mut Out<'_>, field: Field, text: &str) -> Done {
    let text = text.to_owned();
    match field {
        Field::Project => {
            out.push("i.project_id IN (SELECT id FROM projects WHERE key = upper(");
            out.push_bind(text.clone());
            out.push(") OR lower(name) = lower(");
            out.push_bind(text);
            out.push("))");
        }
        Field::Key => {
            out.push("(p.key || '-' || i.number) = upper(");
            out.push_bind(text);
            out.push(")");
        }
        Field::Type => by_name(out, "i.type_id", "issue_types", &text),
        Field::Status => by_name(out, "i.status_id", "statuses", &text),
        Field::StatusCategory => {
            out.push("i.status_id IN (SELECT id FROM statuses WHERE category = ");
            out.push_bind(category_of(&text)?);
            out.push(")");
        }
        Field::Labels => {
            out.push("EXISTS (SELECT 1 FROM unnest(i.labels) l WHERE lower(l) = lower(");
            out.push_bind(text);
            out.push("))");
        }
        Field::Component => {
            membership(out, "issue_components", "component_id", "components", &text)
        }
        Field::FixVersion => membership(out, "issue_versions", "version_id", "fix_versions", &text),
        Field::Sprint => by_name(out, "i.sprint_id", "sprints", &text),
        Field::Resolution if text.eq_ignore_ascii_case("unresolved") => {
            out.push("i.resolution IS NULL");
        }
        Field::Resolution => {
            out.push("lower(i.resolution) = lower(");
            out.push_bind(text);
            out.push(")");
        }
        Field::Parent => {
            out.push("i.parent_id IN (SELECT x.id FROM issues x JOIN projects xp ON xp.id = x.project_id WHERE xp.key || '-' || x.number = upper(");
            out.push_bind(text);
            out.push("))");
        }
        _ => return Err(QueryError::new("this field cannot be compared with =", 0)),
    }
    Ok(())
}

fn membership(out: &mut Out<'_>, link: &str, column: &str, table: &str, name: &str) {
    out.push(format!(
        "EXISTS (SELECT 1 FROM {link} l JOIN {table} t ON t.id = l.{column} WHERE l.issue_id = i.id AND lower(t.name) = lower("
    ));
    out.push_bind(name.to_owned());
    out.push("))");
}

fn contains(out: &mut Out<'_>, field: Field, value: &Value) -> Done {
    let text: String = text_of(value)?.chars().take(200).collect();
    let one = |out: &mut Out<'_>, expr: &str| {
        out.push("position(lower(");
        out.push_bind(text.clone());
        out.push(format!(") in lower({expr})) > 0"));
    };
    match field {
        Field::Summary => one(out, "i.summary"),
        Field::Description => one(out, "i.description_text"),
        Field::Text => {
            out.push("(");
            one(out, "i.summary");
            out.push(" OR ");
            one(out, "i.description_text");
            out.push(" OR EXISTS (SELECT 1 FROM issue_comments c WHERE c.issue_id = i.id AND ");
            one(out, "c.body_text");
            out.push("))");
        }
        _ => {
            return Err(QueryError::new(
                "only text, summary and description support ~",
                0,
            ));
        }
    }
    Ok(())
}

fn ordered(out: &mut Out<'_>, field: Field, op: Op, value: &Value, ctx: &Context) -> Done {
    let sym = symbol(op);
    match field {
        Field::Created | Field::Updated | Field::Resolved => {
            out.push(format!("{} {sym} ", date_column(field)));
            let mut at = moment(value, ctx.now)?;
            if matches!(op, Op::Gt | Op::Le)
                && matches!(value, Value::Text(t) if t.len() == 10 && !t.starts_with(['-', '+']))
            {
                at += day_seconds() - 1;
            }
            out.push_bind(at);
        }
        Field::Due | Field::Start => {
            out.push(format!(
                "{} {sym} ",
                if field == Field::Due {
                    "i.due_date"
                } else {
                    "i.start_date"
                }
            ));
            out.push_bind(date_text(moment(value, ctx.now)?));
        }
        Field::Priority => {
            out.push(format!("i.priority {sym} "));
            out.push_bind(priority_of(text_of(value)?)?);
        }
        Field::Points => {
            out.push(format!("i.points {sym} "));
            out.push_bind(points_of(value)?);
        }
        _ => {
            return Err(QueryError::new(
                "this field cannot be compared with < or >",
                0,
            ));
        }
    }
    Ok(())
}

fn empty(out: &mut Out<'_>, field: Field, negate: bool) -> Done {
    let test = match field {
        Field::Assignee => "i.assignee_id IS NULL",
        Field::Reporter => "i.reporter_id IS NULL",
        Field::Labels => "cardinality(i.labels) = 0",
        Field::Component => "NOT EXISTS (SELECT 1 FROM issue_components WHERE issue_id = i.id)",
        Field::FixVersion => "NOT EXISTS (SELECT 1 FROM issue_versions WHERE issue_id = i.id)",
        Field::Sprint => "i.sprint_id IS NULL",
        Field::Due => "i.due_date IS NULL",
        Field::Start => "i.start_date IS NULL",
        Field::Resolved => "i.resolved_at IS NULL",
        Field::Resolution => "i.resolution IS NULL",
        Field::Parent => "i.parent_id IS NULL",
        Field::Points => "i.points IS NULL",
        Field::Description => "i.description_text = ''",
        Field::Watcher => "NOT EXISTS (SELECT 1 FROM issue_watchers WHERE issue_id = i.id)",
        _ => return Err(QueryError::new("this field is never empty", 0)),
    };
    out.push(if negate {
        format!("NOT ({test})")
    } else {
        test.to_owned()
    });
    Ok(())
}

pub fn order_by(out: &mut Out<'_>, order: &[Order]) -> Done {
    out.push(" ORDER BY ");
    for item in order {
        let expr = match item.field {
            Field::Priority => "i.priority",
            Field::Created => "i.created_at",
            Field::Updated => "i.updated_at",
            Field::Resolved => "i.resolved_at",
            Field::Due => "i.due_date",
            Field::Start => "i.start_date",
            Field::Key => "p.key, i.number",
            Field::Summary => "lower(i.summary)",
            Field::Assignee => "lower(a.display_name)",
            Field::Points => "i.points",
            Field::Rank => "i.rank",
            Field::Status => "(SELECT position FROM statuses WHERE id = i.status_id)",
            Field::Type => "(SELECT position FROM issue_types WHERE id = i.type_id)",
            _ => return Err(QueryError::new("this field cannot be used to sort", 0)),
        };
        out.push(expr);
        out.push(if item.descending {
            " DESC NULLS LAST, "
        } else {
            " ASC NULLS LAST, "
        });
    }
    out.push("i.updated_at DESC, i.id DESC");
    Ok(())
}
