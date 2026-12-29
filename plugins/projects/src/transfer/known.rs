use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::sheet::Sheet;
use crate::issue::parse_key;
use crate::tables::Project;

pub const HIGHEST: i64 = 10_000_000;
const LONGEST_PREFIX: usize = 20;
const ROWS_AT_ONCE: usize = 5000;

const KNOWN: &str = r#"SELECT "number", "old_key", "created_at",
      CASE WHEN "old_key" IS NULL THEN "summary" ELSE '' END FROM "issue"
    WHERE "project_id" = $1 AND "number" > $2
      AND ("old_key" IN (SELECT jsonb_array_elements_text($3 -> 'keys'))
        OR "number" IN (SELECT cast(jsonb_array_elements_text($3 -> 'numbers') AS bigint)))
      AND ("security_id" IS NULL OR "reporter_id" = $3 ->> 'me' OR "assignee_id" = $3 ->> 'me'
        OR "security_id" IN (SELECT cast(jsonb_array_elements_text($3 -> 'open') AS bigint)))
    ORDER BY "number" LIMIT 5000"#;

type Key = (String, i64);
type Seen = (i64, Option<String>, i64, String);

#[acloud::data]
#[derive(Clone)]
pub struct Sight {
    pub me: String,
    pub open: Vec<i64>,
}

#[derive(Default)]
pub struct Known {
    numbers: HashMap<usize, i64>,
    repeats: HashMap<usize, usize>,
}

pub fn old_key(sheet: &Sheet, row: usize) -> Option<Key> {
    let mut told = ["key", "id"].into_iter().map(|name| sheet.read(row, name));
    let found = told.find_map(parse_key);
    found.filter(|(project, number)| project.len() <= LONGEST_PREFIX && *number <= HIGHEST)
}

fn seen(
    project: &Project,
    sheet: &Sheet,
    rows: &HashMap<Key, usize>,
    sight: &Sight,
) -> Result<Vec<Seen>> {
    let home = project.key.to_uppercase();
    let keys: Vec<String> = rows.keys().map(|(name, n)| format!("{name}-{n}")).collect();
    let own = rows.keys().filter(|(name, _)| *name == home);
    let numbers: Vec<i64> = own.map(|(_, number)| *number).collect();
    let asked = json!({"keys": keys, "numbers": numbers, "me": sight.me, "open": sight.open});
    let mut found: Vec<Seen> = Vec::new();
    if sheet.rows.is_empty() || keys.is_empty() {
        return Ok(found);
    }
    loop {
        let last = found.last().map_or(0, |one| one.0);
        let more: Vec<Seen> = acloud::db::statement(KNOWN)
            .bind(project.id.get())
            .bind(last)
            .bind(Json(asked.clone()))
            .rows()?;
        let is_full = more.len() == ROWS_AT_ONCE;
        found.extend(more);
        if !is_full {
            return Ok(found);
        }
    }
}

fn is_same(sheet: &Sheet, row: usize, created: i64, summary: &str) -> bool {
    let told = sheet.days.moment(sheet.read(row, "created"));
    told == Some(created) || sheet.read(row, "summary") == summary
}

impl Known {
    pub fn of(project: &Project, sheet: &Sheet, sight: &Sight) -> Result<Self> {
        let mut rows: HashMap<Key, usize> = HashMap::new();
        let mut repeats = HashMap::new();
        for row in 0..sheet.rows.len() {
            if let Some(key) = old_key(sheet, row) {
                let first = *rows.entry(key).or_insert(row);
                if first != row {
                    repeats.insert(row, first);
                }
            }
        }
        let home = project.key.to_uppercase();
        let mut numbers = HashMap::new();
        for (number, old, created, summary) in seen(project, sheet, &rows, sight)? {
            let row = match old.as_deref().and_then(parse_key) {
                Some(key) => rows.get(&key).copied(),
                None => {
                    let row = rows.get(&(home.clone(), number)).copied();
                    row.filter(|row| is_same(sheet, *row, created, &summary))
                }
            };
            if let Some(row) = row {
                numbers.entry(row).or_insert(number);
            }
        }
        Ok(Self { numbers, repeats })
    }

    pub fn first(&self, row: usize) -> usize {
        self.repeats.get(&row).copied().unwrap_or(row)
    }

    pub fn is_repeat(&self, row: usize) -> bool {
        self.repeats.contains_key(&row)
    }

    pub fn number(&self, row: usize) -> Option<i64> {
        self.numbers.get(&row).copied()
    }

    pub fn is_new(&self, row: usize) -> bool {
        !self.is_repeat(row) && !self.numbers.contains_key(&row)
    }

    pub fn new_rows(&self, sheet: &Sheet) -> Vec<usize> {
        (0..sheet.rows.len())
            .filter(|row| self.is_new(*row))
            .collect()
    }

    pub fn count(&self) -> usize {
        self.numbers.len()
    }
}
