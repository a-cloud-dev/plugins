use acloud::prelude::*;

use crate::dates::DAY;
use crate::project::workdays::DaysOff;
use crate::tables::Project;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Pace {
    pub project_id: i64,
    pub points_a_day: Option<f64>,
    pub days_off: DaysOff,
}

const LATEST: &str = r#"SELECT l."project_id", l."starts_at", l."completed_at", l."completed_points"
    FROM (SELECT s."project_id", s."starts_at", s."completed_at", s."completed_points",
        row_number() OVER (PARTITION BY s."project_id" ORDER BY s."completed_at" DESC) AS "place"
      FROM "sprint" s WHERE s."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
        AND s."state" = 'closed' AND s."starts_at" IS NOT NULL AND s."completed_at" IS NOT NULL
        AND s."completed_points" IS NOT NULL) l
    WHERE l."place" <= 3"#;

type Closed = (i64, i64, i64, f64);

fn pace(project: i64, off: &DaysOff, closed: &[Closed]) -> Option<f64> {
    let own = closed.iter().filter(|sprint| sprint.0 == project);
    let (days, points) = own.fold((0, 0.0), |(days, points), (_, start, end, done)| {
        (days + off.worked(start - DAY, *end).max(1), points + done)
    });
    (points > 0.0).then(|| points / days as f64)
}

pub fn of(projects: &[i64]) -> Result<Vec<Pace>> {
    let closed: Vec<Closed> = acloud::db::statement(LATEST)
        .bind(Json(projects.to_vec()))
        .rows()?;
    let held = Project::query()
        .filter(Project::ID.is_in(projects.to_vec()))
        .all()?;
    let one = |project: &Project| {
        let days_off = DaysOff::of(project);
        let id = project.id.get();
        Pace {
            project_id: id,
            points_a_day: pace(id, &days_off, &closed),
            days_off,
        }
    };
    Ok(held.iter().map(one).collect())
}
