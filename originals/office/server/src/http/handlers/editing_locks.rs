use acloud_core::Cloud;
use acloud_core::editing::Lock;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::Result;
use crate::support::Account;

#[laravel::query]
pub struct Holder {
    connection: String,
}

pub async fn acquire(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(holder): Query<Holder>,
    cloud: Inject<Cloud>,
) -> Result<Json<Value>> {
    let lock = cloud
        .editing
        .acquire_lock(account.user.id, id, &holder.connection)
        .await?;
    Ok(Json(match lock {
        Lock::Acquired { expires_at } => json!({"held": true, "expiresAt": expires_at}),
        Lock::Held { by, expires_at } => {
            json!({"held": false, "by": by, "expiresAt": expires_at})
        }
    }))
}

pub async fn release(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(holder): Query<Holder>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    cloud
        .editing
        .release_lock(account.user.id, id, &holder.connection)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
