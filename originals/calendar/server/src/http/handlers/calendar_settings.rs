use acloud_api::CalendarSettings;
use acloud_core::Cloud;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::{Account, calendar_views};

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Json<CalendarSettings>> {
    let settings = cloud.calendars.settings(account.user.id).await?;
    Ok(Json(calendar_views::convert(&settings)?))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<CalendarSettings>> {
    let input: CalendarSettings = calendar_views::parse_body(&body)?;
    let saved = cloud
        .calendars
        .save_settings(account.user.id, &calendar_views::convert(&input)?)
        .await?;
    Ok(Json(calendar_views::convert(&saved)?))
}
