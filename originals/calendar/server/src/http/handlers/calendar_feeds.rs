use acloud_api::{CalendarImportResult, CalendarView, SubscribeCalendarRequest};
use acloud_core::Cloud;
use acloud_core::calendar::Imported;
use acloud_core::collections::{Collection, Kind};
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::{Failure, Result};
use crate::support::calendar_feed::{self, pull};
use crate::support::{Account, calendar_views};

const MAX_IMPORT_BYTES: usize = calendar_feed::MAX_FEED_BYTES;

pub async fn view(cloud: &Cloud, collection: &Collection) -> Result<CalendarView> {
    let feed = cloud.calendars.subscription(collection.id).await?;
    Ok(match feed {
        Some(feed) => calendar_views::subscribed(collection, &feed),
        None => calendar_views::owned(collection),
    })
}

pub async fn subscribe(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Response> {
    let input: SubscribeCalendarRequest = calendar_views::parse_body(&body)?;
    let url = acloud_core::calendar::normalize_url(&input.url)?;
    calendar_feed::check(&url).map_err(|message| Failure::invalid("url", message))?;
    let (collection, due) = cloud
        .calendars
        .subscribe(
            account.user.id,
            &input.name,
            &input.color,
            &url,
            input.refresh_seconds.map(i64::from),
        )
        .await?;
    pull(&cloud, &due).await;
    Ok((StatusCode::CREATED, Json(view(&cloud, &collection).await?)).into_response())
}

pub async fn refresh(
    Authenticated(account): Authenticated<Account>,
    Params(calendar): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Json<CalendarView>> {
    let due = cloud
        .calendars
        .subscription_of(account.user.id, &calendar)
        .await?;
    pull(&cloud, &due).await;
    let collection = cloud
        .collections
        .find(account.user.id, Kind::Calendar, &due.uri)
        .await?;
    Ok(Json(view(&cloud, &collection).await?))
}

fn result(done: Imported) -> CalendarImportResult {
    let count = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
    CalendarImportResult {
        added: count(done.added),
        updated: count(done.updated),
        removed: count(done.removed),
        skipped: count(done.skipped),
    }
}

pub async fn import(
    Authenticated(account): Authenticated<Account>,
    Params(calendar): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<CalendarImportResult>> {
    if body.len() > MAX_IMPORT_BYTES {
        return Err(laravel::abort_with(413, "the file is too large").into());
    }
    let text = String::from_utf8(body.to_vec())
        .map_err(|_| Failure::invalid("file", "not a text file"))?;
    let done = cloud
        .calendars
        .import_ics(account.user.id, &calendar, &text)
        .await?;
    Ok(Json(result(done)))
}

pub async fn export(
    Authenticated(account): Authenticated<Account>,
    Params(calendar): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let text = cloud
        .calendars
        .export_ics(account.user.id, &calendar)
        .await?;
    Ok((
        [
            ("content-type", "text/calendar; charset=utf-8"),
            (
                "content-disposition",
                "attachment; filename=\"calendar.ics\"",
            ),
        ],
        text,
    )
        .into_response())
}
