use acloud::prelude::*;

use super::ids;
use crate::access;
use crate::dates::{self, DAY};
use crate::issue::rows::{self, IssueRow};

const RECENT_DAYS: i64 = 30;

#[acloud::data]
pub struct Choice {
    pub id: i64,
    pub name: String,
}

#[acloud::data]
#[derive(Default)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub issues: i64,
    pub done: i64,
    pub points: f64,
    pub points_done: f64,
    pub unestimated: i64,
    pub recent: i64,
}

#[acloud::data]
#[derive(Default)]
pub struct Gathered {
    pub choices: Vec<Choice>,
    pub chosen: Option<i64>,
    pub totals: Totals,
    pub done: Vec<IssueRow>,
    pub open: Vec<IssueRow>,
    pub ready: Option<i64>,
}

const EPICS: &str = concat!(
    r#"SELECT i."id", i."summary" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
  WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" AND t."level" = 0
  ORDER BY i."resolved_at" IS NOT NULL, i."rank", i."id" LIMIT 490"#
);

const VERSIONS: &str = r#"SELECT v."id", v."name" FROM "fix_version" v
  WHERE v."project_id" = $1 AND NOT v."archived"
  ORDER BY v."released", coalesce(v."release_date", '~'), v."id" LIMIT 490"#;

const TOTALS: &str = concat!(
    r#"SELECT count(*), count(i."resolved_at"),
    cast(coalesce(sum(i."points"), 0) AS double precision),
    cast(coalesce(sum(i."points") FILTER (WHERE i."resolved_at" IS NOT NULL), 0) AS double precision),
    count(*) FILTER (WHERE i."points" IS NULL AND i."resolved_at" IS NULL),
    count(*) FILTER (WHERE i."resolved_at" >= $4)
  FROM "issue" i WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$5"),
    r#" AND CASE WHEN $2 THEN i."parent_id" = $3
    ELSE EXISTS (SELECT 1 FROM "issue_version" h WHERE h."issue_id" = i."id" AND h."version_id" = $3) END"#
);

const PART: &str = concat!(
    r#"SELECT i."id" FROM "issue" i
  WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$5"),
    r#" AND (i."resolved_at" IS NOT NULL) = $4 AND CASE WHEN $2 THEN i."parent_id" = $3
    ELSE EXISTS (SELECT 1 FROM "issue_version" h WHERE h."issue_id" = i."id" AND h."version_id" = $3) END
  ORDER BY i."resolved_at" DESC, i."rank", i."id" LIMIT 200"#
);

fn totals(project: i64, by_epic: bool, chosen: i64) -> Result<Totals> {
    let found: Option<(i64, i64, f64, f64, i64, i64)> = acloud::db::statement(TOTALS)
        .bind(project)
        .bind(by_epic)
        .bind(chosen)
        .bind(dates::now() - RECENT_DAYS * DAY)
        .bind(access::sight()?)
        .one()?;
    Ok(found.map_or_else(
        Totals::default,
        |(issues, done, points, points_done, unestimated, recent)| Totals {
            issues,
            done,
            points,
            points_done,
            unestimated,
            recent,
        },
    ))
}

fn ready(totals: &Totals) -> Option<i64> {
    let open = totals.issues - totals.done;
    if open == 0 || totals.recent == 0 {
        return None;
    }
    let days = (open * RECENT_DAYS + totals.recent - 1) / totals.recent;
    Some(dates::now() + days * DAY)
}

pub fn of(project: i64, by_epic: bool, wanted: Option<i64>) -> Result<Gathered> {
    let list = match by_epic {
        true => acloud::db::statement(EPICS)
            .bind(project)
            .bind(access::sight()?),
        false => acloud::db::statement(VERSIONS).bind(project),
    };
    let found: Vec<(i64, String)> = list.rows()?;
    let chosen = wanted
        .filter(|id| found.iter().any(|(held, _)| held == id))
        .or_else(|| found.first().map(|(id, _)| *id));
    let choices = found
        .into_iter()
        .map(|(id, name)| Choice { id, name })
        .collect();
    let Some(id) = chosen else {
        return Ok(Gathered::default());
    };
    let part = |resolved: bool| {
        rows::load(&ids(acloud::db::statement(PART)
            .bind(project)
            .bind(by_epic)
            .bind(id)
            .bind(resolved)
            .bind(access::sight()?))?)
    };
    let totals = totals(project, by_epic, id)?;
    Ok(Gathered {
        choices,
        chosen,
        done: part(true)?,
        open: part(false)?,
        ready: ready(&totals),
        totals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days_left(issues: i64, done: i64, recent: i64) -> Option<i64> {
        let totals = Totals {
            issues,
            done,
            recent,
            ..Totals::default()
        };
        ready(&totals).map(|at| (at - dates::now() + DAY / 2) / DAY)
    }

    #[test]
    fn the_day_it_may_be_ready_follows_from_the_last_thirty_days() {
        assert_eq!(days_left(20, 10, 10), Some(30));
        assert_eq!(days_left(11, 10, 10), Some(3));
        assert_eq!(days_left(10, 10, 5), None);
        assert_eq!(days_left(10, 0, 0), None);
    }
}
