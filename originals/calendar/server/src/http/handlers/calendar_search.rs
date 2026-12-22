use acloud_api::{CalendarSearchAnswer, CalendarSearchHit};
use acloud_core::Cloud;
use acloud_core::calendar::{MAX_SEARCH_HITS, SearchHit};
use acloud_core::secret::unix_now;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::convert;

const DEFAULT_LIMIT: u32 = 10;

#[laravel::query]
pub struct Term {
    #[default]
    q: String,
    limit: Option<u32>,
}

pub fn hits(found: &[SearchHit]) -> Result<Vec<CalendarSearchHit>> {
    found
        .iter()
        .map(|hit| {
            Ok(CalendarSearchHit {
                event: convert(&hit.event)?,
                occurrence: convert(&hit.occurrence)?,
                is_past: hit.is_past,
            })
        })
        .collect()
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(term): Query<Term>,
    cloud: Inject<Cloud>,
) -> Result<Json<CalendarSearchAnswer>> {
    let limit = usize::try_from(term.limit.unwrap_or(DEFAULT_LIMIT))
        .unwrap_or(MAX_SEARCH_HITS)
        .clamp(1, MAX_SEARCH_HITS);
    let found = cloud
        .calendars
        .search(account.user.id, &term.q, limit, unix_now())
        .await?;

    Ok(Json(CalendarSearchAnswer {
        hits: hits(&found)?,
    }))
}
