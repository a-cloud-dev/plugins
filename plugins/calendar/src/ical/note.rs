use serde::{Deserialize, Serialize};

use super::time::{When, format_utc};
use super::tree::{Node, Prop, escape};

const NOTE: &str = "X-RESPONSE-COMMENT";
const OTHER: &str = "X-ACLOUD-PROPOSED";
const LONGEST: usize = 500;
const DAY: i64 = 86_400;
const LONGEST_SPAN: i64 = 31 * DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposed {
    pub start: i64,
    pub end: i64,
}

impl Proposed {
    fn is_possible(&self) -> bool {
        let is_date = |at| chrono::DateTime::from_timestamp(at, 0).is_some();
        is_date(self.start) && self.start < self.end && self.end - LONGEST_SPAN <= self.start
    }

    fn read(text: &str) -> Option<Self> {
        let (start, end) = text.split_once('/')?;
        let at = |text| super::time::parse_utc(text);
        let found = Self {
            start: at(start)?,
            end: at(end)?,
        };
        found.is_possible().then_some(found)
    }

    fn written(&self) -> String {
        format!("{}/{}", format_utc(self.start), format_utc(self.end))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Word {
    pub note: String,
    pub proposed: Option<Proposed>,
}

impl Word {
    pub fn new(note: &str, proposed: Option<Proposed>) -> Self {
        Self {
            note: clean(note),
            proposed: proposed.filter(Proposed::is_possible),
        }
    }

    pub fn suits(&self, start: &When) -> bool {
        let is_midnight = |at: i64| at.rem_euclid(DAY) == 0;
        let days = self.proposed.as_ref();
        !start.is_date() || days.is_none_or(|one| is_midnight(one.start) && is_midnight(one.end))
    }

    pub fn is_empty(&self) -> bool {
        self.note.is_empty() && self.proposed.is_none()
    }

    fn at(prop: &Prop) -> Self {
        Self {
            note: clean(prop.param(NOTE).unwrap_or_default()),
            proposed: prop.param(OTHER).and_then(Proposed::read),
        }
    }

    pub fn of(prop: &Prop) -> Self {
        match prop.param("PARTSTAT") {
            None | Some("NEEDS-ACTION") => Self::default(),
            Some(_) => Self::at(prop),
        }
    }

    pub fn told(node: &Node, guest: &Prop) -> Self {
        let own = Self::at(guest);
        let said = node.text("COMMENT").map(|text| clean(&text));
        Self {
            note: said.filter(|text| !text.is_empty()).unwrap_or(own.note),
            ..own
        }
    }

    pub fn beside(&self, prop: Prop) -> Prop {
        let mut prop = without(prop);
        if !self.note.is_empty() {
            prop = prop.with_param(NOTE, &super::write::quote(&self.note));
        }
        self.proposing(prop)
    }

    pub fn proposing(&self, prop: Prop) -> Prop {
        match &self.proposed {
            Some(proposed) => prop.with_param(OTHER, &proposed.written()),
            None => prop,
        }
    }

    pub fn write(&self, node: &mut Node, is_theirs: impl Fn(&Prop) -> bool) -> bool {
        let mut is_new = false;
        node.map_props(|prop| {
            let differs = prop.name == "ATTENDEE" && is_theirs(prop) && Self::of(prop) != *self;
            is_new |= differs;
            differs.then(|| self.beside(prop.clone()))
        });
        is_new
    }

    pub fn comment(&self) -> Option<Prop> {
        (!self.note.is_empty()).then(|| Prop::new("COMMENT", &[], &escape(&self.note)))
    }
}

fn clean(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    line.replace('"', "'")
        .chars()
        .filter(|one| !one.is_control())
        .take(LONGEST)
        .collect()
}

pub fn without(prop: Prop) -> Prop {
    prop.without_param(NOTE).without_param(OTHER)
}

pub fn is_beside(prop: &Prop) -> bool {
    prop.param(NOTE).is_some() || prop.param(OTHER).is_some()
}
