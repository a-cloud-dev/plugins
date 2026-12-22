use acloud_api::{ChatMedia, ChatUpload};
use acloud_dav::ClientAddress;
use acloud_matrix::Matrix;
use axum::Extension;
use axum::body::Body;
use axum::http::{HeaderMap, header};
use axum::response::Response;
use laravel::prelude::*;

use crate::http::Result;
use crate::http::handlers::file_content::client_of;
use crate::support::Account;
use crate::support::chat::fail;

#[laravel::query]
pub struct Named {
    #[default]
    name: String,
    mime: Option<String>,
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Query(named): Query<Named>,
    matrix: Inject<Matrix>,
    headers: HeaderMap,
    address: Option<Extension<ClientAddress>>,
    body: Body,
) -> Result<Json<ChatUpload>> {
    let transfer = matrix
        .cloud
        .transfers
        .acquire(Some(account.user.id), &client_of(address))?;
    let declared = named
        .mime
        .or_else(|| {
            headers
                .get(header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let name: String = named.name.chars().take(255).collect();
    let stored = matrix
        .store_upload(
            account.user.id,
            &declared,
            (!name.is_empty()).then_some(name.as_str()),
            body.into_data_stream(),
        )
        .await
        .map_err(|error| fail(&error))?;
    drop(transfer);
    let media = ChatMedia {
        id: stored.media_id.clone(),
        name: stored.filename.clone().unwrap_or_default(),
        image: acloud_matrix::is_image(&stored.content_type),
        mime: stored.content_type,
        size: stored.size,
    };

    Ok(Json(ChatUpload {
        media_id: stored.media_id,
        media,
    }))
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    matrix: Inject<Matrix>,
    headers: HeaderMap,
) -> Result<Response> {
    matrix
        .media_response(account.user.id, &id, &headers)
        .await
        .map_err(|error| fail(&error))
}
