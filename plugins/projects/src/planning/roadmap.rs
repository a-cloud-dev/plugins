use acloud::prelude::*;

use super::releases::{self, EpicProgress};
use crate::access::{self, Level};
use crate::project::config;

#[acloud::data]
pub struct Bar {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub parent_id: Option<i64>,
    pub sprint_id: Option<i64>,
    pub resolved: bool,
}

#[acloud::data]
pub struct Ahead {
    pub source: i64,
    pub target: i64,
}

#[acloud::data]
pub struct Milestone {
    pub date: String,
    pub name: String,
}

#[acloud::data]
pub struct Roadmap {
    pub epics: Vec<Bar>,
    pub progress: Vec<EpicProgress>,
    pub children: Vec<Bar>,
    pub links: Vec<Ahead>,
    pub milestones: Vec<Milestone>,
}

const EPICS: &str = concat!(
    r#"SELECT jsonb_build_object('id', i."id", 'key', concat(p."key", '-', i."number"),
      'summary', i."summary", 'startDate', i."start_date", 'dueDate', i."due_date", 'parentId', i."parent_id",
      'sprintId', i."sprint_id", 'resolved', i."resolved_at" IS NOT NULL)
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id" JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" AND t."level" = 0
    ORDER BY COALESCE(i."start_date", i."due_date", '9999'), i."rank", i."id" LIMIT 200"#
);

const CHILDREN: &str = concat!(
    r#"SELECT jsonb_build_object('id', i."id", 'key', concat(p."key", '-', i."number"),
      'summary', i."summary", 'startDate', i."start_date", 'dueDate', i."due_date", 'parentId', i."parent_id",
      'sprintId', i."sprint_id", 'resolved', i."resolved_at" IS NOT NULL)
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id" JOIN "issue" e ON e."id" = i."parent_id"
    JOIN "issue_type" t ON t."id" = e."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" AND e."archived_at" IS NULL"#,
    seen!("e", "$2"),
    r#" AND t."level" = 0
    ORDER BY i."resolved_at" IS NOT NULL, i."rank", i."id" LIMIT 1000"#
);

const AHEAD: &str = concat!(
    r#"SELECT l."from_id", l."to_id" FROM "issue_link" l
    JOIN "issue" a ON a."id" = l."from_id" JOIN "issue" b ON b."id" = l."to_id"
    WHERE a."project_id" = $1"#,
    seen!("a", "$2"),
    r#" AND b."project_id" = $1"#,
    seen!("b", "$2"),
    r#" AND l."kind" = 'blocks'
    ORDER BY l."id" LIMIT 1000"#
);

pub fn of(project: i64) -> Result<Roadmap> {
    access::require(project, Level::Viewer)?;
    let bars = |text| -> Result<Vec<Bar>> {
        let rows: Vec<(Json<Bar>,)> = acloud::db::statement(text)
            .bind(project)
            .bind(access::sight()?)
            .rows()?;
        Ok(rows.into_iter().map(|(Json(bar),)| bar).collect())
    };
    let ahead: Vec<(i64, i64)> = acloud::db::statement(AHEAD)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    let versions = config::versions(project)?.into_iter();
    Ok(Roadmap {
        epics: bars(EPICS)?,
        progress: releases::epic_progress(project)?,
        children: bars(CHILDREN)?,
        links: ahead
            .into_iter()
            .map(|(source, target)| Ahead { source, target })
            .collect(),
        milestones: versions
            .filter(|version| !version.archived)
            .filter_map(|version| {
                Some(Milestone {
                    date: version.release_date?,
                    name: version.name,
                })
            })
            .collect(),
    })
}
