use acloud_api::FreeBusyAnswer;
use acloud_core::Cloud;
use laravel::prelude::*;

use crate::http::{Failure, Result};
use crate::support::{Account, share_views};

#[laravel::query]
pub struct Window {
    people: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(window): Query<Window>,
    cloud: Inject<Cloud>,
) -> Result<Json<FreeBusyAnswer>> {
    let (Some(from), Some(to)) = (window.from, window.to) else {
        return Err(Failure::invalid("range", "required"));
    };
    let people: Vec<i64> = window
        .people
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|id| id.trim().parse().ok())
        .collect();
    let found = cloud
        .calendars
        .busy(account.user.id, &people, from, to)
        .await?;

    Ok(Json(FreeBusyAnswer {
        from_ms: from,
        to_ms: to,
        people: share_views::busy(&found),
    }))
}
