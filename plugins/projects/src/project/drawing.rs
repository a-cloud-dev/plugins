use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;

use super::{config, statuses};
use crate::fail;
use crate::tables::Project;

pub const ANY: &str = "any";
const FURTHEST: f64 = 100_000.0;

pub type Drawing = BTreeMap<String, (f64, f64)>;

pub fn of(project: &Project) -> Drawing {
    let held = project.drawing.as_ref();
    held.map(|held| held.0.clone()).unwrap_or_default()
}

pub fn place(project: i64, status: Option<i64>, (x, y): (f64, f64)) -> Result<()> {
    if ![x, y].iter().all(|at| at.abs() <= FURTHEST) {
        return Err(fail::invalid(
            "This place is too far away.",
            "Dieser Platz ist zu weit weg.",
        ));
    }
    let key = match status {
        Some(id) => statuses::one(project, id)?.id.to_string(),
        None => ANY.to_owned(),
    };
    let known = config::statuses(project)?;
    let mut held = Project::get(Id::from(project))?;
    let mut drawing = of(&held);
    drawing.retain(|key, _| key == ANY || known.iter().any(|s| s.id.to_string() == *key));
    drawing.insert(key, (x, y));
    held.drawing = Some(Json(drawing));
    held.update().map(drop)
}
