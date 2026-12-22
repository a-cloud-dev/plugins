use acloud_api::ImportResult;
use acloud_core::Cloud;
use axum::body::Bytes;
use axum::http::header;
use axum::response::Response;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;

pub const MAX_IMPORT_BYTES: usize = 6 * 1024 * 1024;

#[laravel::query]
pub struct Selection {
    uids: Option<String>,
}

pub async fn import(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<ImportResult>)> {
    let text = std::str::from_utf8(&body)
        .map_err(|_| crate::http::Failure::invalid("body", "invalid:the file is not UTF-8 text"))?;
    let report = cloud.contacts.import(account.user.id, &book, text).await?;
    let result = ImportResult {
        created: i64::try_from(report.created).unwrap_or(i64::MAX),
        skipped: i64::try_from(report.skipped).unwrap_or(i64::MAX),
        failed: report.failed,
        change_id: report.changed.map(|changed| changed.change_id),
    };

    Ok((StatusCode::CREATED, Json(result)))
}

pub async fn export(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    Query(selection): Query<Selection>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let uids: Option<Vec<String>> = selection.uids.as_deref().map(|list| {
        list.split(',')
            .filter(|uid| !uid.is_empty())
            .map(str::to_owned)
            .collect()
    });
    let text = cloud
        .contacts
        .export(account.user.id, &book, uids.as_deref())
        .await?;
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "text/vcard; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"contacts.vcf\"",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(text.into())
        .map_err(|error| laravel::Error::new(500, error))?;

    Ok(response)
}
