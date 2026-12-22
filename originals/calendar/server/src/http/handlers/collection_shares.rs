use acloud_api::{
    CollectionShare, CreateCollectionShare, NewCollectionGrantee, UpdateCollectionShare,
};
use acloud_core::Cloud;
use acloud_core::collections::Kind;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::calendar_views::parse_body;
use crate::support::{Account, share_views};

pub async fn list(
    account: &Account,
    cloud: &Cloud,
    kind: Kind,
    home: &str,
) -> Result<Json<Vec<CollectionShare>>> {
    let entries = cloud
        .collections
        .shares_of(account.user.id, kind, home)
        .await?;

    Ok(Json(entries.iter().map(share_views::share).collect()))
}

pub async fn add(
    account: &Account,
    cloud: &Cloud,
    kind: Kind,
    home: &str,
    body: &Bytes,
) -> Result<(StatusCode, Json<CollectionShare>)> {
    let input: CreateCollectionShare = parse_body(body)?;
    let role = share_views::role_in(input.role);
    let id = match input.grantee {
        NewCollectionGrantee::User { id } => {
            cloud
                .collections
                .share_with_user(account.user.id, kind, home, id, role)
                .await?
        }
        NewCollectionGrantee::Group { id } => {
            cloud
                .collections
                .share_with_group(account.user.id, kind, home, id, role)
                .await?
        }
    };
    let entries = cloud
        .collections
        .shares_of(account.user.id, kind, home)
        .await?;
    let created = entries
        .iter()
        .find(|entry| entry.id == id)
        .ok_or(acloud_core::Error::NotFound)?;

    Ok((StatusCode::CREATED, Json(share_views::share(created))))
}

pub async fn change(account: &Account, cloud: &Cloud, id: i64, body: &Bytes) -> Result<StatusCode> {
    let input: UpdateCollectionShare = parse_body(body)?;
    cloud
        .collections
        .set_share_role(account.user.id, id, share_views::role_in(input.role))
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove(account: &Account, cloud: &Cloud, id: i64) -> Result<StatusCode> {
    cloud.collections.unshare(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
