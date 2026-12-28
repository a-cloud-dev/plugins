use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::unchecked;
use crate::tables::{NewReminder, Reminder};
use crate::work::jobs;
use crate::{dates, signals, zone};

const AT_ONCE: usize = 500;
const LATEST_TOMORROW: i64 = 2 * dates::DAY;

fn people() -> Result<Vec<(String,)>> {
    let latest = dates::date_text(zone::here().now + LATEST_TOMORROW);
    acloud::db::statement(
        r#"SELECT DISTINCT i."assignee_id" FROM "issue" i
           WHERE i."assignee_id" IS NOT NULL AND i."resolved_at" IS NULL AND i."archived_at" IS NULL
             AND i."due_date" IS NOT NULL AND i."due_date" <= $1
             AND NOT EXISTS (SELECT 1 FROM "reminder" r WHERE r."issue_id" = i."id"
               AND r."user_id" = i."assignee_id" AND r."due_date" = i."due_date")
           ORDER BY i."assignee_id""#,
    )
    .bind(latest)
    .rows()
}

fn due_for(person: &str, tomorrow: String) -> Result<Vec<(i64,)>> {
    acloud::db::statement(
        r#"SELECT i."id" FROM "issue" i
           WHERE i."assignee_id" = $1 AND i."resolved_at" IS NULL AND i."archived_at" IS NULL
             AND i."due_date" IS NOT NULL AND i."due_date" <= $2
             AND NOT EXISTS (SELECT 1 FROM "reminder" r WHERE r."issue_id" = i."id"
               AND r."user_id" = i."assignee_id" AND r."due_date" = i."due_date")
           ORDER BY i."id" LIMIT 500"#,
    )
    .bind(person.to_owned())
    .bind(tomorrow)
    .rows()
}

fn due() -> Result<Vec<(i64, String)>> {
    let people = people()?;
    let people: Vec<&str> = people.iter().map(|(person,)| person.as_str()).collect();
    let mut found = Vec::new();
    for (person, clock) in people.iter().zip(zone::of_people(&people)?) {
        if !clock.is_morning() {
            continue;
        }
        let tomorrow = dates::date_text(clock.local() + dates::DAY);
        let today = clock.date();
        let issues = due_for(person, tomorrow)?;
        found.extend(issues.into_iter().map(|(id,)| (id, today.clone())));
        if found.len() >= AT_ONCE {
            break;
        }
    }
    found.truncate(AT_ONCE);
    Ok(found)
}

pub fn send_due() -> Result<()> {
    let found = due()?;
    let is_full = found.len() == AT_ONCE;
    for (id, today) in found {
        let loaded = unchecked(id)?;
        let (Some(person), Some(date)) = (&loaded.issue.assignee_id, &loaded.issue.due_date) else {
            continue;
        };
        Reminder::insert(NewReminder {
            user_id: person.clone(),
            issue_id: id,
            due_date: date.clone(),
        })?;
        if access::may(loaded.project.id.get(), person, Level::Viewer)? {
            signals::remind(&loaded.issue, &loaded.project.key, person, date, &today)?;
        }
    }
    if is_full {
        jobs::REMIND_DUE.enqueue(&())?;
    }
    Ok(())
}
