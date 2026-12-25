use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;

const AT_ONCE: usize = 100;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct PersonRef {
    pub id: String,
    pub name: String,
}

#[derive(Default)]
pub struct Names(BTreeMap<String, String>);

impl Names {
    pub fn of<'a>(ids: impl IntoIterator<Item = &'a String>) -> Result<Self> {
        let wanted: BTreeSet<String> = ids.into_iter().cloned().collect();
        let wanted: Vec<String> = wanted.into_iter().collect();
        let mut found = BTreeMap::new();
        for some in wanted.chunks(AT_ONCE) {
            let people = acloud::people(some)?;
            found.extend(people.into_iter().map(|person| (person.id, person.name)));
        }
        Ok(Self(found))
    }

    pub fn knows(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    pub fn name(&self, id: &str) -> String {
        self.0.get(id).cloned().unwrap_or_else(|| "?".to_owned())
    }

    pub fn person(&self, id: &str) -> PersonRef {
        PersonRef {
            id: id.to_owned(),
            name: self.name(id),
        }
    }
}
