use acloud_api::CollectionShare;
use acloud_core::Cloud;
use acloud_core::collections::Kind;
use axum::body::Bytes;
use laravel::prelude::*;

use super::collection_shares as shares;
use crate::http::Result;
use crate::support::Account;

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Params(calendar): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<CollectionShare>>> {
    shares::list(&account, &cloud, Kind::Calendar, &calendar).await
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(calendar): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<CollectionShare>)> {
    shares::add(&account, &cloud, Kind::Calendar, &calendar, &body).await
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<StatusCode> {
    shares::change(&account, &cloud, id, &body).await
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    shares::remove(&account, &cloud, id).await
}
