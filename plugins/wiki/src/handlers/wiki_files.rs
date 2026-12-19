use acloud_api::WikiAttachment;
use acloud_core::Cloud;
use acloud_core::wiki::is_inline_image;
use acloud_dav::ClientAddress;
use axum::Extension;
use axum::body::Body;
use axum::http::{HeaderMap, header};
use axum::response::Response;
use laravel::prelude::*;

use super::file_content::client_of;
use crate::http::Result;
use crate::support::Account;
use crate::support::wiki_files as files;

#[laravel::query]
pub struct Name {
    #[default]
    name: String,
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Params(page): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<WikiAttachment>>> {
    let found = cloud.wiki.attachments(account.user.id, page).await?;

    Ok(Json(found.iter().map(files::attachment).collect()))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(page): Params<i64>,
    Query(name): Query<Name>,
    cloud: Inject<Cloud>,
    address: Option<Extension<ClientAddress>>,
    headers: HeaderMap,
    body: Body,
) -> Result<(StatusCode, Json<WikiAttachment>)> {
    let _transfer = cloud
        .transfers
        .acquire(Some(account.user.id), &client_of(address))?;
    let mime = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let stored = cloud
        .wiki
        .store_attachment(
            account.user.id,
            page,
            &name.name,
            mime,
            body.into_data_stream(),
        )
        .await?;

    Ok((StatusCode::CREATED, Json(files::attachment(&stored))))
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let found = cloud.wiki.attachment(account.user.id, id).await?;
    let stream = cloud.wiki.read_attachment(&found).await?;

    files::serve(
        &found,
        is_inline_image(&found.mime),
        Body::from_stream(stream),
    )
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.wiki.delete_attachment(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
