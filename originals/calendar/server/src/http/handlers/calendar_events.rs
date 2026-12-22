use acloud_api::{
    CreateEventRequest, EventChanges, EventRange, RsvpRequest, Scope, UpdateEventRequest,
};
use acloud_core::calendar::Update;
use acloud_core::{Cloud, Error as CoreError};
use axum::body::Bytes;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::{Failure, Result};
use crate::support::{Account, calendar_views};

const STALE: &str = "stale_event";

#[laravel::query]
pub struct Window {
    from: Option<i64>,
    to: Option<i64>,
    calendars: Option<String>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum RemovalScope {
    This,
    Following,
    All,
}

impl From<RemovalScope> for Scope {
    fn from(scope: RemovalScope) -> Self {
        match scope {
            RemovalScope::This => Self::This,
            RemovalScope::Following => Self::Following,
            RemovalScope::All => Self::All,
        }
    }
}

#[laravel::query]
pub struct Removal {
    scope: Option<RemovalScope>,
    #[serde(rename = "recurrenceId")]
    recurrence_id: Option<String>,
    #[serde(rename = "expectedSequence")]
    expected_sequence: Option<i64>,
}

fn stale(error: CoreError) -> Failure {
    match error {
        CoreError::Changed => laravel::abort_with(409, STALE).into(),
        other => other.into(),
    }
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(window): Query<Window>,
    cloud: Inject<Cloud>,
) -> Result<Json<EventRange>> {
    let only: Option<Vec<String>> = window.calendars.as_deref().map(|list| {
        list.split(',')
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect()
    });
    let (Some(from), Some(to)) = (window.from, window.to) else {
        return Err(Failure::invalid("range", "required"));
    };
    let found = cloud
        .calendars
        .range(account.user.id, from, to, only.as_deref())
        .await?;

    Ok(Json(calendar_views::range(&found, from, to)?))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Response> {
    let input: CreateEventRequest = calendar_views::parse_body(&body)?;
    let fields = calendar_views::convert(&input.fields)?;
    let rules: Vec<_> = calendar_views::convert(&input.recurrence_rules)?;
    let created = cloud
        .calendars
        .create(account.user.id, &input.calendar_id, &fields, &rules)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(calendar_views::changes(&created)?),
    )
        .into_response())
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params((calendar, uid)): Params<(String, String)>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<EventChanges>> {
    let input: UpdateEventRequest = calendar_views::parse_body(&body)?;
    let patch = calendar_views::convert(&input.patch)?;
    let rules: Option<Vec<_>> = input
        .recurrence_rules
        .as_ref()
        .map(calendar_views::convert)
        .transpose()?;
    let change = Update {
        scope: calendar_views::convert(&input.scope)?,
        recurrence_id: input.recurrence_id.as_deref(),
        patch: &patch,
        rules: rules.as_deref(),
        move_to: input.move_to_calendar.as_deref(),
        expected_sequence: input.expected_sequence,
    };
    let changes = cloud
        .calendars
        .update(account.user.id, &calendar, &uid, change)
        .await
        .map_err(stale)?;

    Ok(Json(calendar_views::changes(&changes)?))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params((calendar, uid)): Params<(String, String)>,
    Query(removal): Query<Removal>,
    cloud: Inject<Cloud>,
) -> Result<Json<EventChanges>> {
    let scope = removal.scope.map_or(Scope::All, Scope::from);
    let changes = cloud
        .calendars
        .delete(
            account.user.id,
            &calendar,
            &uid,
            calendar_views::convert(&scope)?,
            removal.recurrence_id.as_deref(),
            removal.expected_sequence,
        )
        .await
        .map_err(stale)?;

    Ok(Json(calendar_views::changes(&changes)?))
}

pub async fn undo(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Json<EventChanges>> {
    let restored = cloud
        .calendars
        .undo(account.user.id, &id)
        .await
        .map_err(stale)?;

    Ok(Json(calendar_views::changes(&restored)?))
}

pub async fn rsvp(
    Authenticated(account): Authenticated<Account>,
    Params((calendar, uid)): Params<(String, String)>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<EventChanges>> {
    let input: RsvpRequest = calendar_views::parse_body(&body)?;
    let status = calendar_views::convert(&input.status)?;
    let changes = cloud
        .calendars
        .rsvp(account.user.id, &calendar, &uid, status)
        .await
        .map_err(stale)?;

    Ok(Json(calendar_views::changes(&changes)?))
}
