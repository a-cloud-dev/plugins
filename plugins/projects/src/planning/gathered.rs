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
    pub steps: Vec<Step>,
}

#[acloud::data]
pub struct Step {
    pub name: String,
    pub remaining: f64,
    pub done: f64,
    pub added: f64,
}

const STEPS: &str = concat!(
    r#"WITH "held" AS (SELECT i."created_at", i."resolved_at",
        CASE WHEN $6 THEN coalesce(i."points", 0) ELSE 1 END AS "size"
      FROM "issue" i WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$4"),
    r#" AND CASE WHEN $2 THEN i."parent_id" = $3
        ELSE EXISTS (SELECT 1 FROM "issue_version" h WHERE h."issue_id" = i."id" AND h."version_id" = $3) END),
    "span" AS (SELECT s."id", s."name", s."starts_at" AS "since", coalesce(s."completed_at", $5) AS "until"
      FROM "sprint" s WHERE s."project_id" = $1 AND s."state" <> 'planned' AND s."starts_at" IS NOT NULL
        AND coalesce(s."completed_at", $5) >= (SELECT min("created_at") FROM "held")
      ORDER BY s."starts_at" DESC, s."id" DESC LIMIT 15)
    SELECT p."name",
      cast(coalesce(sum(h."size") FILTER (WHERE h."created_at" <= p."until" AND (h."resolved_at" IS NULL OR h."resolved_at" > p."until")), 0) AS double precision),
      cast(coalesce(sum(h."size") FILTER (WHERE h."resolved_at" >= p."since" AND h."resolved_at" <= p."until"), 0) AS double precision),
      cast(coalesce(sum(h."size") FILTER (WHERE h."created_at" > p."since" AND h."created_at" <= p."until"), 0) AS double precision)
    FROM "span" p CROSS JOIN "held" h
    GROUP BY p."id", p."name", p."since" ORDER BY p."since", p."id""#
);

fn steps(project: i64, by_epic: bool, chosen: i64, has_points: bool) -> Result<Vec<Step>> {
    let rows: Vec<(String, f64, f64, f64)> = acloud::db::statement(STEPS)
        .bind(project)
        .bind(by_epic)
        .bind(chosen)
        .bind(access::sight()?)
        .bind(dates::now())
        .bind(has_points)
        .rows()?;
    let one = |(name, remaining, done, added)| Step {
        name,
        remaining,
        done,
        added,
    };
    Ok(rows.into_iter().map(one).collect())
}

const EPICS: &str = concat!(
    r#"SELECT i."id", i."summary" FROM "issue" i
  WHERE i."type_id" = ANY(ARRAY(SELECT t."id" FROM "issue_type" t WHERE t."project_id" = $1 AND t."level" = 0))
    AND i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#"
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
        steps: steps(project, by_epic, id, totals.points > 0.0)?,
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
