use acloud::prelude::*;

use super::ids;
use super::releases::{self, EpicProgress};
use crate::access::{self, Level};
use crate::issue::rows::{self, IssueRow};
use crate::project::config;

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
    pub epics: Vec<IssueRow>,
    pub progress: Vec<EpicProgress>,
    pub children: Vec<IssueRow>,
    pub links: Vec<Ahead>,
    pub milestones: Vec<Milestone>,
}

const EPICS: &str = r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL AND t."level" = 0
    ORDER BY COALESCE(i."start_date", i."due_date", '9999'), i."rank", i."id" LIMIT 200"#;

const CHILDREN: &str = r#"SELECT i."id" FROM "issue" i JOIN "issue" e ON e."id" = i."parent_id"
    JOIN "issue_type" t ON t."id" = e."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL AND e."archived_at" IS NULL AND t."level" = 0
    ORDER BY i."resolved_at" IS NOT NULL, i."rank", i."id" LIMIT 1000"#;

const AHEAD: &str = r#"SELECT l."from_id", l."to_id" FROM "issue_link" l
    JOIN "issue" a ON a."id" = l."from_id" JOIN "issue" b ON b."id" = l."to_id"
    WHERE a."project_id" = $1 AND b."project_id" = $1 AND l."kind" = 'blocks'
    ORDER BY l."id" LIMIT 1000"#;

pub fn of(project: i64) -> Result<Roadmap> {
    access::require(project, Level::Viewer)?;
    let shown = |text| ids(acloud::db::statement(text).bind(project));
    let ahead: Vec<(i64, i64)> = acloud::db::statement(AHEAD).bind(project).rows()?;
    let versions = config::versions(project)?.into_iter();
    Ok(Roadmap {
        epics: rows::load(&shown(EPICS)?)?,
        progress: releases::epic_progress(project)?,
        children: rows::load(&shown(CHILDREN)?)?,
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
