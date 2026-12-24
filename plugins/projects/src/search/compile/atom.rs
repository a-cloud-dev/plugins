use std::collections::BTreeSet;
use std::collections::btree_map::{BTreeMap, Entry};

use acloud::serde_json::{Value, json};

pub const TEXT_SLOTS: usize = 3;

pub type Slot = &'static str;

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Bound {
    Whole(i64),
    Real(f64),
    Day(String),
}

impl Bound {
    fn value(&self) -> Value {
        match self {
            Self::Whole(n) => json!(n),
            Self::Real(n) => json!(n),
            Self::Day(day) => json!(day),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Atom {
    In(Slot, BTreeSet<String>),
    Out(Slot, BTreeSet<String>),
    Low(Slot, Bound),
    High(Slot, Bound),
    Empty(Slot, bool),
    Like(Slot, String),
    Unlike(Slot, String),
    Text(bool, String),
}

#[derive(Clone, Debug, Default)]
pub struct Clause {
    sets: BTreeMap<Slot, BTreeSet<String>>,
    outs: BTreeMap<Slot, BTreeSet<String>>,
    lows: BTreeMap<Slot, Bound>,
    highs: BTreeMap<Slot, Bound>,
    empties: BTreeMap<Slot, bool>,
    likes: BTreeMap<Slot, Vec<String>>,
    unlikes: BTreeMap<Slot, Vec<String>>,
    texts: Vec<(bool, String)>,
    pub also: Vec<Clause>,
    pub impossible: bool,
    pub settled: bool,
}

fn holds_many(slot: Slot) -> bool {
    matches!(
        slot,
        "label" | "component" | "fixversion" | "affected" | "watcher"
    )
}

fn tighten(held: &mut BTreeMap<Slot, Bound>, slot: Slot, bound: Bound, higher: bool) {
    match held.entry(slot) {
        Entry::Vacant(entry) => {
            entry.insert(bound);
        }
        Entry::Occupied(mut entry) => {
            if (bound > *entry.get()) == higher {
                entry.insert(bound);
            }
        }
    }
}

impl Clause {
    pub fn of(atoms: Vec<Atom>) -> Self {
        let mut clause = Self::default();
        for atom in atoms {
            clause.add(atom);
        }
        clause
    }

    pub fn projects(&self) -> Option<Vec<i64>> {
        let found = self.sets.get("project")?;
        Some(found.iter().filter_map(|id| id.parse().ok()).collect())
    }

    pub fn only(&mut self, ids: BTreeSet<String>) {
        self.add(Atom::In("id", ids));
    }

    fn add(&mut self, atom: Atom) {
        match atom {
            Atom::In(slot, set) => self.listed(slot, set),
            Atom::Out(slot, set) => self.outs.entry(slot).or_default().extend(set),
            Atom::Low(slot, bound) => tighten(&mut self.lows, slot, bound, true),
            Atom::High(slot, bound) => tighten(&mut self.highs, slot, bound, false),
            Atom::Empty(slot, wanted) => {
                self.impossible |= self.empties.insert(slot, wanted) == Some(!wanted);
            }
            Atom::Like(slot, pattern) => self.likes.entry(slot).or_default().push(pattern),
            Atom::Unlike(slot, pattern) => self.unlikes.entry(slot).or_default().push(pattern),
            Atom::Text(wanted, pattern) => self.spelled(wanted, pattern),
        }
    }

    fn listed(&mut self, slot: Slot, set: BTreeSet<String>) {
        self.impossible |= set.is_empty();
        match self.sets.entry(slot) {
            Entry::Vacant(entry) => {
                entry.insert(set);
            }
            Entry::Occupied(_) if holds_many(slot) => {
                self.also.push(Self::of(vec![Atom::In(slot, set)]));
            }
            Entry::Occupied(mut entry) => {
                entry.get_mut().retain(|value| set.contains(value));
                self.impossible |= entry.get().is_empty();
            }
        }
    }

    fn spelled(&mut self, wanted: bool, pattern: String) {
        if self.texts.len() < TEXT_SLOTS {
            self.texts.push((wanted, pattern));
        } else {
            self.also.push(Self::of(vec![Atom::Text(wanted, pattern)]));
        }
    }

    pub fn parameter(&self) -> Value {
        let bounds = |held: &BTreeMap<Slot, Bound>| -> BTreeMap<Slot, Value> {
            held.iter().map(|(slot, at)| (*slot, at.value())).collect()
        };
        json!({
            "in": self.sets,
            "out": self.outs,
            "low": bounds(&self.lows),
            "high": bounds(&self.highs),
            "empty": self.empties,
            "like": self.likes,
            "unlike": self.unlikes,
            "text": self.texts,
            "all": self.settled,
        })
    }
}
