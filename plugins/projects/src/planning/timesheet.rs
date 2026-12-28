use std::collections::{BTreeMap, HashMap};

use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::access::{self, Visible};
use crate::dates::{self, DAY};
use crate::names::Names;
use crate::project::directory;
use crate::transfer::export;
use crate::zone;

const MOST_LINES: usize = 500;
const MOST_ENTRIES: i64 = 5_000;
const DAYS: usize = 7;
const LATELY_DAYS: i64 = 28;

#[acloud::data]
#[derive(Default)]
pub struct SheetOpen {
    #[serde(default)]
    pub week: String,
    #[serde(default)]
    pub person: String,
    #[serde(default)]
    pub project: String,
}

#[acloud::data]
pub struct SheetLine {
    pub id: String,
    pub key: String,
    pub title: String,
    pub days: Vec<i64>,
}

#[acloud::data]
pub struct Sheet {
    pub from: String,
    pub everyone: bool,
    pub person: String,
    pub name: String,
    pub project: String,
    pub lines: Vec<SheetLine>,
    pub days: Vec<i64>,
}

const ISSUES: &str = concat!(
    r#"SELECT cast(i."id" AS text), concat(p."key", '-', i."number"), i."summary", w."worked_on", cast(sum(w."minutes") AS bigint)
    FROM "worklog" w JOIN "issue" i ON i."id" = w."issue_id" JOIN "project" p ON p."id" = i."project_id"
    WHERE w."worked_on" >= $2 AND w."worked_on" <= $3 AND w."user_id" = $4 AND ($5 = 0 OR i."project_id" = $5)
      AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$1"),
    r#" GROUP BY i."id", p."key", i."number", i."summary", w."worked_on" ORDER BY p."key", i."number""#
);

const LATELY: &str = concat!(
    r#"SELECT cast(i."id" AS text), concat(p."key", '-', i."number"), i."summary"
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id" JOIN "status" st ON st."id" = i."status_id"
      LEFT JOIN (SELECT "issue_id", max("worked_on") AS "day" FROM "worklog"
        WHERE "user_id" = $2 AND "worked_on" >= $3 GROUP BY "issue_id") w ON w."issue_id" = i."id"
    WHERE (w."day" IS NOT NULL OR (i."assignee_id" = $2 AND st."category" = 'progress'))
      AND i."archived_at" IS NULL AND ($4 = 0 OR i."project_id" = $4)
      AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$1"),
    r#" ORDER BY w."day" DESC NULLS LAST, i."updated_at" DESC LIMIT 10"#
);

const PEOPLE: &str = concat!(
    r#"SELECT w."user_id", w."worked_on", cast(sum(w."minutes") AS bigint)
    FROM "worklog" w JOIN "issue" i ON i."id" = w."issue_id"
    WHERE w."worked_on" >= $2 AND w."worked_on" <= $3 AND ($4 = 0 OR i."project_id" = $4)
      AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$1"),
    r#" GROUP BY w."user_id", w."worked_on""#
);

const ENTRIES: &str = concat!(
    r#"SELECT w."worked_on", w."user_id", concat(p."key", '-', i."number"), i."summary", w."minutes", w."note"
    FROM "worklog" w JOIN "issue" i ON i."id" = w."issue_id" JOIN "project" p ON p."id" = i."project_id"
    WHERE w."worked_on" >= $2 AND w."worked_on" <= $3 AND ($4 = '' OR w."user_id" = $4) AND ($5 = 0 OR i."project_id" = $5)
      AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$1"),
    r#" ORDER BY w."worked_on", w."id" LIMIT $6"#
);

const EVERYONE: &str = "all";

struct Asked {
    dates: Vec<String>,
    person: String,
    project: i64,
}

impl Asked {
    fn of(open: &SheetOpen) -> Result<Self> {
        let day = dates::parse_date(&open.week).unwrap_or_else(crate::zone::clock);
        let start = dates::start_of_week(day);
        let mut project = 0;
        if !open.project.is_empty() {
            project = directory::resolve(&open.project)?;
        }
        let person = match open.person.as_str() {
            "" => access::person(),
            EVERYONE => String::new(),
            other => other.to_owned(),
        };
        let week = 0..DAYS as i64;
        Ok(Self {
            dates: week.map(|n| dates::date_text(start + n * DAY)).collect(),
            person,
            project,
        })
    }

    fn place(&self, date: &str) -> Option<usize> {
        self.dates.iter().position(|day| day == date)
    }

    fn ends(&self) -> (String, String) {
        (self.dates[0].clone(), self.dates[DAYS - 1].clone())
    }
}

fn of_person(asked: &Asked) -> Result<Vec<SheetLine>> {
    let (from, until) = asked.ends();
    let found: Vec<(String, String, String, String, i64)> = acloud::db::statement(ISSUES)
        .bind(Visible::load()?.sight())
        .bind(from)
        .bind(until)
        .bind(asked.person.clone())
        .bind(asked.project)
        .rows()?;
    let mut lines: Vec<SheetLine> = Vec::new();
    for (id, key, title, date, minutes) in found {
        if lines.last().is_none_or(|line| line.id != id) {
            let days = vec![0; DAYS];
            lines.push(SheetLine {
                id,
                key,
                title,
                days,
            });
        }
        if let (Some(line), Some(day)) = (lines.last_mut(), asked.place(&date)) {
            line.days[day] += minutes;
        }
    }
    Ok(lines)
}

fn worked_lately(asked: &Asked, lines: &mut Vec<SheetLine>) -> Result<()> {
    let since = dates::date_text(zone::clock() - LATELY_DAYS * DAY);
    let found: Vec<(String, String, String)> = acloud::db::statement(LATELY)
        .bind(Visible::load()?.sight())
        .bind(asked.person.clone())
        .bind(since)
        .bind(asked.project)
        .rows()?;
    for (id, key, title) in found {
        if lines.iter().all(|line| line.id != id) {
            let days = vec![0; DAYS];
            lines.push(SheetLine {
                id,
                key,
                title,
                days,
            });
        }
    }
    Ok(())
}

fn of_everyone(asked: &Asked) -> Result<Vec<SheetLine>> {
    let (from, until) = asked.ends();
    let found: Vec<(String, String, i64)> = acloud::db::statement(PEOPLE)
        .bind(Visible::load()?.sight())
        .bind(from)
        .bind(until)
        .bind(asked.project)
        .rows()?;
    let mut held: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for (person, date, minutes) in found {
        let days = held.entry(person).or_insert_with(|| vec![0; DAYS]);
        if let Some(day) = asked.place(&date) {
            days[day] += minutes;
        }
    }
    let names = Names::load(held.keys().cloned())?;
    let mut lines: Vec<SheetLine> = held
        .into_iter()
        .map(|(id, days)| SheetLine {
            title: names.get(&id).unwrap_or_default(),
            key: String::new(),
            id,
            days,
        })
        .collect();
    lines.sort_by_cached_key(|line| line.title.to_lowercase());
    Ok(lines)
}

pub fn of(open: &SheetOpen) -> Result<Sheet> {
    let asked = Asked::of(open)?;
    let everyone = asked.person.is_empty();
    let mut lines = if everyone {
        of_everyone(&asked)?
    } else {
        of_person(&asked)?
    };
    if asked.person == access::person() {
        worked_lately(&asked, &mut lines)?;
    }
    let sum = |day: usize| lines.iter().map(|line| line.days[day]).sum();
    let days = (0..DAYS).map(sum).collect();
    lines.truncate(MOST_LINES);
    let name = Names::load([asked.person.clone()])?.get(&asked.person);
    Ok(Sheet {
        from: asked.dates[0].clone(),
        everyone,
        name: name.unwrap_or_default(),
        person: asked.person,
        project: open.project.clone(),
        lines,
        days,
    })
}

type Entry = (String, String, String, String, i32, String);

pub fn file(open: &SheetOpen) -> Result<Blob> {
    let asked = Asked::of(open)?;
    let (from, until) = asked.ends();
    let found: Vec<Entry> = acloud::db::statement(ENTRIES)
        .bind(Visible::load()?.sight())
        .bind(from)
        .bind(until)
        .bind(asked.person)
        .bind(asked.project)
        .bind(MOST_ENTRIES)
        .rows()?;
    let people: HashMap<&str, ()> = found.iter().map(|entry| (entry.1.as_str(), ())).collect();
    let names = Names::load(people.keys().map(|id| (*id).to_owned()))?;
    let mut rows = vec![["Date", "Person", "Key", "Title", "Minutes", "Note"].map(str::to_owned)];
    rows.extend(
        found
            .iter()
            .map(|(date, person, key, title, minutes, note)| {
                let person = names.get(person).unwrap_or_default();
                [
                    date.clone(),
                    export::safe(&person),
                    key.clone(),
                    export::safe(title),
                    minutes.to_string(),
                    export::safe(note),
                ]
            }),
    );
    let text = export::table(&rows)
        .ok_or_else(|| acloud::Error::internal("the export could not be written"))?;
    export::kept("timesheet.csv", &text)
}
