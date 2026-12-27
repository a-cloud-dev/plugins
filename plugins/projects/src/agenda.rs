use acloud::prelude::*;

#[acloud::shell]
mod home {
    use acloud::Timestamp;
    use acloud::prelude::*;
    use acloud::shell::AgendaEntry;

    #[agenda]
    fn due(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
        crate::agenda::entries(start, end, limit)
    }
}

use acloud::shell::AgendaEntry;
use acloud::{Subject, Timestamp};

use crate::access::Visible;
use crate::issue::rows;
use crate::personal;
use crate::signals;
use crate::zone;

const SEARCHED: usize = 200;

pub fn entries(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
    let visible = Visible::load()?;
    let ids = personal::assigned_ids(&visible, 0, SEARCHED)?;
    let (first, last) = zone::days_between(start.unix_seconds(), end.unix_seconds());
    Ok(rows::load(&ids)?
        .into_iter()
        .filter(|r| {
            r.due_date
                .as_ref()
                .is_some_and(|d| *d >= first && *d <= last)
        })
        .take(limit as usize)
        .map(|r| AgendaEntry {
            about: Subject::new("issue", r.id),
            detail: r.key.clone(),
            path: signals::path(&r.project_key, r.number),
            starts_at: None,
            title: r.summary,
        })
        .collect())
}
