use acloud_api::{
    ContactChanges, ContactList, ContactView, CreateContactRequest, MergeRequest, RelabelRequest,
    UpdateContactRequest,
};
use acloud_core::contacts::MAX_PAGE;
use acloud_core::{Cloud, Error as CoreError};
use axum::body::Bytes;
use axum::http::header;
use axum::response::Response;
use laravel::prelude::*;

use crate::http::{Failure, Result};
use crate::support::{
    Account,
    calendar_views::{convert, parse_body},
    contact_views,
};

const STALE: &str = "stale_contact";

#[laravel::query]
pub struct Search {
    book: Option<String>,
    q: Option<String>,
    label: Option<String>,
    #[default]
    offset: u32,
    limit: Option<u32>,
}

#[laravel::query]
pub struct Removal {
    #[serde(rename = "expectedEtag")]
    expected_etag: Option<String>,
}

fn stale(error: CoreError) -> Failure {
    match error {
        CoreError::Changed => laravel::abort_with(409, STALE).into(),
        other => other.into(),
    }
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(search): Query<Search>,
    cloud: Inject<Cloud>,
) -> Result<Json<ContactList>> {
    let limit = search
        .limit
        .map_or(100, |value| usize::try_from(value).unwrap_or(MAX_PAGE));
    let found = cloud
        .contacts
        .list(
            account.user.id,
            search.book.as_deref(),
            search.q.as_deref(),
            search.label.as_deref(),
            usize::try_from(search.offset).unwrap_or(0),
            limit,
        )
        .await?;

    Ok(Json(contact_views::list(&found)?))
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params((book, uid)): Params<(String, String)>,
    cloud: Inject<Cloud>,
) -> Result<Json<ContactView>> {
    let found = cloud.contacts.contact(account.user.id, &book, &uid).await?;

    Ok(Json(convert(&found)?))
}

pub async fn photo(
    Authenticated(account): Authenticated<Account>,
    Params((book, uid)): Params<(String, String)>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let (media, bytes) = cloud.contacts.photo(account.user.id, &book, &uid).await?;
    let response = Response::builder()
        .header(header::CONTENT_TYPE, media)
        .header(header::CACHE_CONTROL, "private, no-cache")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CONTENT_SECURITY_POLICY, "default-src 'none'")
        .body(bytes.into())
        .map_err(|error| laravel::Error::new(500, error))?;

    Ok(response)
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<ContactChanges>)> {
    let input: CreateContactRequest = parse_body(&body)?;
    let fields = convert(&input.fields)?;
    let created = cloud
        .contacts
        .create(account.user.id, &book, &fields, input.photo.as_deref())
        .await?;

    Ok((StatusCode::CREATED, Json(contact_views::changes(&created)?)))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params((book, uid)): Params<(String, String)>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<ContactChanges>> {
    let input: UpdateContactRequest = parse_body(&body)?;
    let patch = convert(&input.patch)?;
    let changes = cloud
        .contacts
        .update(account.user.id, &book, &uid, &patch, &input.expected_etag)
        .await
        .map_err(stale)?;

    Ok(Json(contact_views::changes(&changes)?))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params((book, uid)): Params<(String, String)>,
    Query(removal): Query<Removal>,
    cloud: Inject<Cloud>,
) -> Result<Json<ContactChanges>> {
    let changes = cloud
        .contacts
        .delete(
            account.user.id,
            &book,
            &uid,
            removal.expected_etag.as_deref(),
        )
        .await
        .map_err(stale)?;

    Ok(Json(contact_views::changes(&changes)?))
}

pub async fn relabel(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<ContactChanges>> {
    let input: RelabelRequest = parse_body(&body)?;
    let changes = cloud
        .contacts
        .relabel(
            account.user.id,
            &book,
            &input.uids,
            &input.add,
            &input.remove,
        )
        .await
        .map_err(stale)?;

    Ok(Json(contact_views::changes(&changes)?))
}

pub async fn merge(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<ContactChanges>> {
    let input: MergeRequest = parse_body(&body)?;
    let fields = convert(&input.fields)?;
    let changes = cloud
        .contacts
        .merge(account.user.id, &book, &input.keep, &input.absorb, &fields)
        .await
        .map_err(stale)?;

    Ok(Json(contact_views::changes(&changes)?))
}

pub async fn undo(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Json<ContactChanges>> {
    let restored = cloud
        .contacts
        .undo(account.user.id, &id)
        .await
        .map_err(stale)?;

    Ok(Json(contact_views::changes(&restored)?))
}
