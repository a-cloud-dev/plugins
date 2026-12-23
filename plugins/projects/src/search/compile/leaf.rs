use std::collections::BTreeSet;

use acloud::prelude::*;

use super::super::QueryError;
use super::super::ast::{Field, Func, Op, Value};
use super::super::values::{category_of, moment, number_of, people_of, priority_of, text_of};
use super::atom::{Atom, Bound, Slot};
use super::keys;
use super::own::Own;
use super::scope::{Named, Scope};
use super::{Clauses, cross, one};
use crate::dates::{self, DAY};

const CONTAINS_CHARS: usize = 200;

pub struct Leaf<'a> {
    pub scope: &'a Scope<'a>,
    pub now: i64,
    pub negated: bool,
    pub own: &'a [String],
}

struct Span {
    slot: Slot,
    can_be_empty: bool,
    below: Bound,
    low: Bound,
    high: Bound,
    above: Bound,
}

fn words(values: &[Value]) -> Result<Vec<String>> {
    let found: std::result::Result<Vec<String>, QueryError> = values
        .iter()
        .map(|v| text_of(v).map(str::to_lowercase))
        .collect();
    Ok(found?)
}

pub fn pattern(text: &str) -> String {
    let short: String = text.chars().take(CONTAINS_CHARS).collect();
    let mut found = String::from("%");
    for letter in short.to_lowercase().chars() {
        if matches!(letter, '%' | '_' | '\\') {
            found.push('\\');
        }
        found.push(letter);
    }
    found.push('%');
    found
}

fn unfit(english: &str, german: &str) -> acloud::Error {
    QueryError::new(english, german, 0).into()
}

impl Leaf<'_> {
    pub fn equal(&self, field: Field, values: &[Value]) -> Result<Clauses> {
        match field {
            Field::Own(at) => {
                let found = self.own_field(at)?.equal(values, self.now)?;
                Ok(self.set("id", found))
            }
            Field::Text | Field::Comment | Field::Summary | Field::Description => {
                self.contains(field, values)
            }
            Field::Points
            | Field::Created
            | Field::Updated
            | Field::Resolved
            | Field::Due
            | Field::Start => self.spans(field, values),
            Field::Resolution => self.resolution(values),
            Field::Rank => Err(unfit(
                "this field cannot be compared with =",
                "Dieses Feld kann nicht mit = verglichen werden",
            )),
            _ => self.listed(field, values),
        }
    }

    fn own_field(&self, at: usize) -> Result<Own> {
        Own::find(self.scope, self.own.get(at).map_or("", String::as_str))
    }

    fn versions(&self, values: &[Value]) -> Result<BTreeSet<String>> {
        let mut names = Vec::new();
        let mut released = Vec::new();
        for value in values {
            match value {
                Value::Func(Func::ReleasedVersions, _) => released.push("true".to_owned()),
                Value::Func(Func::UnreleasedVersions, _) => released.push("false".to_owned()),
                other => names.push(text_of(other)?.to_lowercase()),
            }
        }
        let mut found = self.scope.ids(Named::Version, &names)?;
        found.extend(self.scope.ids(Named::Released, &released)?);
        Ok(found)
    }

    fn listed(&self, field: Field, values: &[Value]) -> Result<Clauses> {
        let named = |named: Named| self.scope.ids(named, &words(values)?);
        let (slot, set) = match field {
            Field::Project => ("project", named(Named::Project)?),
            Field::Type => ("type", named(Named::Type)?),
            Field::Status => ("status", named(Named::Status)?),
            Field::Security => ("security", named(Named::Security)?),
            Field::Team => ("team", named(Named::Team)?),
            Field::Component => ("component", named(Named::Component)?),
            Field::FixVersion => ("fixversion", self.versions(values)?),
            Field::Voter => ("id", keys::voted(values)?),
            Field::Key => ("id", keys::keys(self.scope, values)?),
            Field::Parent => ("parent", self.scope.issues(&words(values)?)?),
            Field::Labels => ("label", words(values)?.into_iter().collect()),
            Field::StatusCategory => ("status", self.categories(values)?),
            Field::Sprint => ("sprint", self.sprints(values)?),
            Field::Priority => ("priority", priorities(values)?),
            Field::Reporter => ("reporter", people(values)?),
            Field::Watcher => ("watcher", people(values)?),
            _ => ("assignee", people(values)?),
        };
        Ok(self.set(slot, set))
    }

    pub fn set(&self, slot: Slot, set: BTreeSet<String>) -> Clauses {
        match (self.negated, set.is_empty()) {
            (false, _) => one(Atom::In(slot, set)),
            (true, false) => one(Atom::Out(slot, set)),
            (true, true) => vec![Vec::new()],
        }
    }

    fn categories(&self, values: &[Value]) -> Result<BTreeSet<String>> {
        let mut found = Vec::new();
        for value in values {
            found.push(category_of(text_of(value)?)?.to_owned());
        }
        self.scope.ids(Named::Category, &found)
    }

    fn sprints(&self, values: &[Value]) -> Result<BTreeSet<String>> {
        let mut names = Vec::new();
        let mut states = Vec::new();
        for value in values {
            match value {
                Value::Func(Func::OpenSprints, _) => states.push("active".to_owned()),
                Value::Func(Func::FutureSprints, _) => states.push("planned".to_owned()),
                Value::Func(Func::ClosedSprints, _) => states.push("closed".to_owned()),
                other => names.push(text_of(other)?.to_lowercase()),
            }
        }
        let mut found = self.scope.ids(Named::Sprint, &names)?;
        found.extend(self.scope.ids(Named::SprintState, &states)?);
        Ok(found)
    }

    fn resolution(&self, values: &[Value]) -> Result<Clauses> {
        let mut names: BTreeSet<String> = words(values)?.into_iter().collect();
        if !names.remove("unresolved") {
            return Ok(self.set("resolution", names));
        }
        if self.negated {
            return Ok(vec![vec![
                Atom::Empty("resolution", false),
                Atom::Out("resolution", names),
            ]]);
        }
        let mut found = one(Atom::Empty("resolution", true));
        if !names.is_empty() {
            found.push(vec![Atom::In("resolution", names)]);
        }
        Ok(found)
    }

    fn spans(&self, field: Field, values: &[Value]) -> Result<Clauses> {
        let mut found: Clauses = if self.negated {
            vec![Vec::new()]
        } else {
            Vec::new()
        };
        for value in values {
            let span = span_of(field, value, self.now)?;
            if self.negated {
                found = cross(found, outside(span))?;
            } else {
                found.push(vec![
                    Atom::Low(span.slot, span.low),
                    Atom::High(span.slot, span.high),
                ]);
            }
        }
        Ok(found)
    }

    pub fn contains(&self, field: Field, values: &[Value]) -> Result<Clauses> {
        if matches!(field, Field::Own(_) | Field::Comment) {
            let mut found = BTreeSet::new();
            for value in values {
                found.extend(match field {
                    Field::Own(at) => self.own_field(at)?.contains(value)?,
                    _ => keys::said(value)?,
                });
            }
            return Ok(self.set("id", found));
        }
        let mut atoms = Vec::new();
        for value in values {
            let pattern = pattern(text_of(value)?);
            atoms.push(match (field, self.negated) {
                (Field::Text, negated) => Atom::Text(!negated, pattern),
                (Field::Summary, false) => Atom::Like("summary", pattern),
                (Field::Summary, true) => Atom::Unlike("summary", pattern),
                (Field::Description, false) => Atom::Like("description", pattern),
                (Field::Description, true) => Atom::Unlike("description", pattern),
                _ => {
                    return Err(unfit(
                        "only text, summary and description support ~",
                        "Nur text, summary und description unterstützen ~",
                    ));
                }
            });
        }
        Ok(if self.negated {
            vec![atoms]
        } else {
            atoms.into_iter().map(|atom| vec![atom]).collect()
        })
    }

    pub fn ordered(&self, field: Field, op: Op, value: &Value) -> Result<Clauses> {
        if let Field::Own(at) = field {
            let found = self.own_field(at)?.ordered(op, value, self.now)?;
            return Ok(self.set("id", found));
        }
        if field == Field::Priority {
            return self.priority(op, value);
        }
        let span = if matches!(field, Field::Created | Field::Updated | Field::Resolved)
            && !is_day(value)
        {
            whole(field, moment(value, self.now)?, 0)
        } else {
            span_of(field, value, self.now)?
        };
        let op = if self.negated { opposite(op) } else { op };
        let mut found = one(match op {
            Op::Gt => Atom::Low(span.slot, span.above),
            Op::Ge => Atom::Low(span.slot, span.low),
            Op::Lt => Atom::High(span.slot, span.below),
            _ => Atom::High(span.slot, span.high),
        });
        if self.negated && span.can_be_empty {
            found.push(vec![Atom::Empty(span.slot, true)]);
        }
        Ok(found)
    }

    fn priority(&self, op: Op, value: &Value) -> Result<Clauses> {
        let at = priority_of(text_of(value)?)?;
        let fits = |n: &i32| match op {
            Op::Gt => *n > at,
            Op::Ge => *n >= at,
            Op::Lt => *n < at,
            _ => *n <= at,
        };
        let set = (1..=5).filter(fits).map(|n| n.to_string()).collect();
        Ok(self.set("priority", set))
    }

    pub fn empty(&self, field: Field) -> Result<Clauses> {
        if let Field::Own(at) = field {
            let filled = self.own_field(at)?.filled()?;
            let opposite = Leaf {
                negated: !self.negated,
                ..*self
            };
            return Ok(opposite.set("id", filled));
        }
        let slot = match field {
            Field::Assignee => "assignee",
            Field::Reporter => "reporter",
            Field::Labels => "label",
            Field::Component => "component",
            Field::FixVersion => "fixversion",
            Field::Sprint => "sprint",
            Field::Due => "due",
            Field::Start => "start",
            Field::Resolved => "resolved",
            Field::Resolution => "resolution",
            Field::Parent => "parent",
            Field::Security => "security",
            Field::Team => "team",
            Field::Points => "points",
            Field::Description => "description",
            Field::Watcher => "watcher",
            Field::Flagged => "flagged",
            Field::Archived => "archived",
            _ => {
                return Err(unfit(
                    "this field is never empty",
                    "Dieses Feld ist nie leer",
                ));
            }
        };
        Ok(one(Atom::Empty(slot, !self.negated)))
    }
}

pub fn is_day(value: &Value) -> bool {
    matches!(value, Value::Text(t) if t.len() == 10 && !t.starts_with(['-', '+']))
}

fn opposite(op: Op) -> Op {
    match op {
        Op::Gt => Op::Le,
        Op::Ge => Op::Lt,
        Op::Lt => Op::Ge,
        _ => Op::Gt,
    }
}

fn priorities(values: &[Value]) -> Result<BTreeSet<String>> {
    values
        .iter()
        .map(|value| Ok(priority_of(text_of(value)?)?.to_string()))
        .collect()
}

fn people(values: &[Value]) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for value in values {
        found.extend(people_of(value)?);
    }
    Ok(found)
}

fn whole(field: Field, low: i64, length: i64) -> Span {
    let slot = match field {
        Field::Created => "created",
        Field::Updated => "updated",
        _ => "resolved",
    };
    Span {
        slot,
        can_be_empty: slot == "resolved",
        below: Bound::Whole(low - 1),
        low: Bound::Whole(low),
        high: Bound::Whole(low + length),
        above: Bound::Whole(low + length + 1),
    }
}

fn span_of(field: Field, value: &Value, now: i64) -> Result<Span> {
    match field {
        Field::Points => {
            let at = number_of(value)?;
            Ok(Span {
                slot: "points",
                can_be_empty: true,
                below: Bound::Real(at.next_down()),
                low: Bound::Real(at),
                high: Bound::Real(at),
                above: Bound::Real(at.next_up()),
            })
        }
        Field::Due | Field::Start => {
            let at = moment(value, now)?;
            let day = |shift: i64| Bound::Day(dates::date_text(at + shift * DAY));
            Ok(Span {
                slot: if field == Field::Due { "due" } else { "start" },
                can_be_empty: true,
                below: day(-1),
                low: day(0),
                high: day(0),
                above: day(1),
            })
        }
        Field::Created | Field::Updated | Field::Resolved => {
            let start = moment(value, now)?.div_euclid(DAY) * DAY;
            Ok(whole(field, start, DAY - 1))
        }
        _ => Err(unfit(
            "this field cannot be compared with < or >",
            "Dieses Feld kann nicht mit < oder > verglichen werden",
        )),
    }
}

fn outside(span: Span) -> Clauses {
    let mut found = vec![
        vec![Atom::High(span.slot, span.below)],
        vec![Atom::Low(span.slot, span.above)],
    ];
    if span.can_be_empty {
        found.push(vec![Atom::Empty(span.slot, true)]);
    }
    found
}
