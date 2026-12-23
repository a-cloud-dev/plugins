use std::collections::HashMap;

use acloud::Result;

use crate::once;

const AT_ONCE: usize = 100;

fn key(id: &str) -> String {
    format!("name:{id}")
}

pub fn known(id: &str, name: &str) {
    once::put(key(id), Some(name.to_owned()));
}

pub struct Names(HashMap<String, String>);

impl Names {
    pub fn load(ids: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut wanted: Vec<String> = ids.into_iter().filter(|id| !id.is_empty()).collect();
        wanted.sort();
        wanted.dedup();
        let mut found = HashMap::new();
        wanted.retain(|id| match once::get::<Option<String>>(&key(id)) {
            Some(name) => {
                found.extend(name.map(|name| (id.clone(), name)));
                false
            }
            None => true,
        });
        for chunk in wanted.chunks(AT_ONCE) {
            for person in acloud::people(chunk)? {
                found.insert(person.id, person.name);
            }
        }
        for id in wanted {
            once::put(key(&id), found.get(&id).cloned());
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
