use acloud::prelude::*;

use super::ids;
use super::sprints::{self, SprintView};
use crate::issue::history;
use crate::tables::{Issue, Sprint};
use crate::{dates, fail, signals};

const CLOSING_SECONDS: i64 = 60;

const TAKEN_OUT: &str = r#"SELECT DISTINCT i."id" FROM "issue" i
    JOIN "activity" a ON a."issue_id" = i."id" LEFT JOIN "sprint" s ON s."id" = i."sprint_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL AND coalesce(s."state", '') <> 'active'
      AND a."field" = 'sprint' AND a."old_value" = $2 AND a."at" >= $3 AND a."at" <= $4
    ORDER BY i."id""#;

fn bring_back(sprint: &Sprint, closed_at: i64) -> Result<()> {
    let found = ids(acloud::db::statement(TAKEN_OUT)
        .bind(sprint.project_id)
        .bind(sprint.name.clone())
        .bind(closed_at)
        .bind(closed_at + CLOSING_SECONDS))?;
    for id in found {
        let mut issue = Issue::get(Id::from(id))?;
        let from = match issue.sprint_id {
            Some(held) => Some(Sprint::get(Id::from(held))?.name),
            None => None,
        };
        issue.sprint_id = Some(sprint.id.get());
        issue.updated_at = dates::now();
        issue.update()?;
        history::activity(id, "sprint", from, Some(sprint.name.clone()))?;
    }
    Ok(())
}

pub fn run(id: i64, ends_at: i64) -> Result<SprintView> {
    let mut sprint = sprints::managed(id)?;
    let Some(closed_at) = sprint.completed_at.filter(|_| sprint.state == "closed") else {
        return Err(fail::invalid(
            "Only a completed sprint can be reopened.",
            "Nur ein abgeschlossener Sprint kann wieder geöffnet werden.",
        ));
    };
    sprints::in_order(sprint.starts_at.unwrap_or(closed_at), ends_at)?;
    bring_back(&sprint, closed_at)?;
    if Issue::query().filter(Issue::SPRINT_ID.eq(id)).count()? == 0 {
        return Err(fail::invalid(
            "All issues of this sprint are in running sprints now.",
            "Alle Vorgänge dieses Sprints liegen jetzt in laufenden Sprints.",
        ));
    }
    sprint.state = "active".to_owned();
    sprint.completed_at = None;
    sprint.completed_points = None;
    sprint.ends_at = Some(ends_at);
    sprint.update()?;
    signals::members_changed(sprint.project_id)?;
    Ok(sprint.into())
}
