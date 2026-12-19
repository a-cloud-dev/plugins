use acloud_api as api;
use acloud_core::wiki::Attachment;
use axum::body::Body;
use axum::http::{HeaderValue, header};
use axum::response::Response;

use super::content::disposition;
use crate::http::Result;

const SANDBOX_POLICY: &str = "sandbox; default-src 'none'; frame-ancestors 'self'";

pub fn attachment(found: &Attachment) -> api::WikiAttachment {
    api::WikiAttachment {
        id: found.id,
        page_id: found.page_id,
        name: found.name.clone(),
        mime: found.mime.clone(),
        size: found.size,
        url: format!("/wiki/attachments/{}", found.id),
    }
}

pub fn file_name(title: &str, extension: &str) -> String {
    let stem: String = title
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || " -_.".contains(character) {
                character
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    let stem = stem.trim().trim_matches('.');
    let stem = if stem.is_empty() { "page" } else { stem };

    format!("{stem}.{extension}")
}

pub fn download(name: &str, mime: &'static str, bytes: Vec<u8>) -> Result<Response> {
    build(
        Response::builder()
            .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
            .header(header::CONTENT_DISPOSITION, disposition(name, false))
            .header(header::CONTENT_LENGTH, bytes.len()),
        Body::from(bytes),
    )
}

pub fn serve(found: &Attachment, is_inline: bool, body: Body) -> Result<Response> {
    let mime = if is_inline {
        HeaderValue::from_str(&found.mime)
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"))
    } else {
        HeaderValue::from_static("application/octet-stream")
    };
    build(
        Response::builder()
            .header(header::CONTENT_TYPE, mime)
            .header(
                header::CONTENT_DISPOSITION,
                disposition(&found.name, is_inline),
            )
            .header(header::CONTENT_LENGTH, found.size)
            .header(header::ETAG, format!("\"{}\"", found.blob))
            .header(header::CONTENT_SECURITY_POLICY, SANDBOX_POLICY),
        body,
    )
}

fn build(builder: axum::http::response::Builder, body: Body) -> Result<Response> {
    Ok(builder
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, no-cache")
        .body(body)
        .map_err(|error| laravel::Error::msg(error.to_string()))?)
}
