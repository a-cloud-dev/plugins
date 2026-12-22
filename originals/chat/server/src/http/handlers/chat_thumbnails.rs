use acloud_core::Cloud;
use acloud_matrix::Matrix;
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use laravel::prelude::*;

use crate::http::Result;
use crate::http::handlers::file_thumbnails::Rendition;
use crate::services::Thumbnails;
use crate::support::Account;

const THUMBNAIL_MIMES: [&str; 6] = [
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
    "image/bmp",
    "image/tiff",
];

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Query(rendition): Query<Rendition>,
    matrix: Inject<Matrix>,
    cloud: Inject<Cloud>,
    thumbnails: Inject<Thumbnails>,
    headers: HeaderMap,
) -> Result<Response> {
    if !cloud.chat.media_visible_to(account.user.id, &id).await? {
        return Err(laravel::abort(404).into());
    }
    let media = matrix.cloud.chat.media(&id).await?;
    if !THUMBNAIL_MIMES.contains(&media.content_type.as_str()) {
        return Err(laravel::abort(404).into());
    }
    let size = if rendition.size == Some(1024) {
        1024
    } else {
        256
    };
    let tag = format!("\"{}-{size}\"", media.blob);
    let base = Response::builder()
        .header(header::ETAG, &tag)
        .header(header::CACHE_CONTROL, "private, max-age=3600")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    if headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        == Some(tag.as_str())
    {
        return Ok(base
            .status(StatusCode::NOT_MODIFIED)
            .body(axum::body::Body::empty())
            .map_err(|error| laravel::Error::msg(error.to_string()))?);
    }
    let source = cloud.files.blobs().path(&media.blob)?;
    let bytes = thumbnails
        .get(&source, &media.blob, size, &media.content_type)
        .await
        .map_err(|_| laravel::abort(404))?;

    Ok(base
        .header(header::CONTENT_TYPE, HeaderValue::from_static("image/webp"))
        .body(axum::body::Body::from(bytes))
        .map_err(|error| laravel::Error::msg(error.to_string()))?)
}
