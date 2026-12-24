use std::collections::HashMap;

use acloud::prelude::*;

use super::sheet::Sheet;
use super::stages::plain_name;
use crate::fail;
use crate::tables::IssueType;

const LOWEST: i32 = 2;
const SAME: [[&str; 2]; 4] = [
    ["task", "aufgabe"],
    ["subtask", "teilaufgabe"],
    ["subtask", "unteraufgabe"],
    ["bug", "fehler"],
];

pub struct Kinds {
    types: Vec<IssueType>,
    keys: HashMap<String, usize>,
    names: HashMap<String, Option<usize>>,
}

impl Kinds {
    pub fn new(types: Vec<IssueType>, sheet: &Sheet) -> Self {
        let mut keys = HashMap::new();
        let mut names = HashMap::new();
        for row in 0..sheet.rows.len() {
            for name in ["key", "id"] {
                let own = sheet.read(row, name);
                if !own.is_empty() {
                    keys.insert(own.to_lowercase(), row);
                }
            }
            names
                .entry(sheet.read(row, "summary").to_lowercase())
                .and_modify(|held| *held = None)
                .or_insert(Some(row));
        }
        Self { types, keys, names }
    }

    pub fn parent_key(sheet: &Sheet, row: usize) -> String {
        let key = sheet.read(row, "parent");
        let key = if key.is_empty() {
            sheet.read(row, "parent name")
        } else {
            key
        };
        key.to_lowercase()
    }

    pub fn keyed(&self, key: &str) -> Option<usize> {
        self.keys.get(&key.to_lowercase()).copied()
    }

    pub fn row_of(&self, sheet: &Sheet, row: usize) -> Option<usize> {
        let key = Self::parent_key(sheet, row);
        let named = || {
            let is_named = !sheet.read(row, "parent name").is_empty();
            self.names.get(&key).copied().flatten().filter(|_| is_named)
        };
        self.keys.get(&key).copied().or_else(named)
    }

    fn named(&self, name: &str) -> Option<&IssueType> {
        let name = plain_name(name);
        let same = SAME.iter().filter(|pair| pair.contains(&name.as_str()));
        let others = same.flatten().copied();
        std::iter::once(name.as_str())
            .chain(others)
            .find_map(|name| {
                let mut types = self.types.iter();
                types.find(|kind| plain_name(&kind.name) == name)
            })
    }

    fn plain(&self, level: i32) -> Option<&IssueType> {
        let fitting = self.types.iter().filter(|kind| kind.level == level);
        let task = self.named("Task").filter(|kind| kind.level == level);
        task.or_else(|| fitting.min_by_key(|kind| kind.id))
    }

    fn assumed(&self, sheet: &Sheet, row: usize) -> Option<&IssueType> {
        let above = self.row_of(sheet, row).filter(|above| *above != row);
        let level = above.map_or(1, |above| {
            let kind = self.named(sheet.read(above, "type"));
            kind.map_or(LOWEST, |kind| (kind.level + 1).min(LOWEST))
        });
        self.plain(level).or_else(|| self.plain(1))
    }

    pub fn is_known(&self, name: &str) -> bool {
        name.is_empty() || plain_name(name) == "issue" || self.named(name).is_some()
    }

    pub fn of(&self, sheet: &Sheet, row: usize) -> Result<&IssueType> {
        let name = sheet.read(row, "type");
        let found = match self.named(name) {
            Some(kind) => Some(kind),
            None if name.is_empty() || sheet.is_lenient() => self.assumed(sheet, row),
            None => None,
        };
        found.ok_or_else(|| {
            fail::invalid(
                &format!("Unknown type {name}."),
                &format!("Unbekannter Typ {name}."),
            )
        })
    }

    pub fn level(&self, id: i64) -> Option<i32> {
        let kind = self.types.iter().find(|kind| kind.id.get() == id);
        kind.map(|kind| kind.level)
    }
}
