use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::unchecked;
use crate::tables::{NewReminder, Reminder};
use crate::work::jobs;
use crate::{dates, signals};

const AT_ONCE: usize = 500;

fn due() -> Result<Vec<(i64,)>> {
    let tomorrow = dates::date_text(dates::now() + dates::DAY);
    acloud::db::statement(
        r#"SELECT i."id" FROM "issue" i
           WHERE i."assignee_id" IS NOT NULL AND i."resolved_at" IS NULL AND i."archived_at" IS NULL
             AND i."due_date" IS NOT NULL AND i."due_date" <= $1
             AND NOT EXISTS (SELECT 1 FROM "reminder" r WHERE r."issue_id" = i."id"
               AND r."user_id" = i."assignee_id" AND r."due_date" = i."due_date")
           ORDER BY i."id" LIMIT 500"#,
    )
    .bind(tomorrow)
    .rows()
}

pub fn send_due() -> Result<()> {
    let found = due()?;
    let is_full = found.len() == AT_ONCE;
    for (id,) in found {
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
            signals::remind(&loaded.issue, &loaded.project.key, person, date)?;
        }
    }
    if is_full {
        jobs::REMIND_DUE.enqueue(&())?;
    }
    Ok(())
}
