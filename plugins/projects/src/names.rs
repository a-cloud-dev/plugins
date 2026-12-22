use std::collections::HashMap;

use acloud::Result;

const AT_ONCE: usize = 100;

pub struct Names(HashMap<String, String>);

impl Names {
    pub fn load(ids: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut wanted: Vec<String> = ids.into_iter().filter(|id| !id.is_empty()).collect();
        wanted.sort();
        wanted.dedup();
        let mut found = HashMap::new();
        for chunk in wanted.chunks(AT_ONCE) {
            for person in acloud::people(chunk)? {
                found.insert(person.id, person.name);
            }
        }
        Ok(Self(found))
    }

    pub fn get(&self, id: &str) -> Option<String> {
        self.0.get(id).cloned()
    }

    pub fn of(&self, id: Option<&str>) -> Option<String> {
        id.and_then(|id| self.get(id))
    }
}
