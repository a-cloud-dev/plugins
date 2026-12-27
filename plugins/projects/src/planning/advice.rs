use acloud::prelude::*;

use crate::tables::Sprint;

const LAST: u32 = 5;
const LEAST: usize = 3;

#[acloud::data]
pub struct Usual {
    pub low: f64,
    pub high: f64,
    pub sprints: usize,
}

pub fn usual(project: i64) -> Result<Option<Usual>> {
    let closed = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.eq("closed".to_owned()))
        .filter(Sprint::COMPLETED_POINTS.gt(0.0))
        .order_by_desc("completed_at")
        .page(acloud::http::Page {
            offset: 0,
            limit: LAST,
        })
        .all()?;
    let done: Vec<f64> = closed.iter().filter_map(|s| s.completed_points).collect();
    Ok((done.len() >= LEAST).then(|| Usual {
        low: done.iter().copied().fold(f64::INFINITY, f64::min),
        high: done.iter().copied().fold(0.0, f64::max),
        sprints: done.len(),
    }))
}
