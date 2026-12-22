use acloud_api::{AddressBookName, AddressBookView};
use acloud_core::Cloud;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::{Account, calendar_views, contact_views};

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<AddressBookView>>> {
    let books = cloud.contacts.books(account.user.id).await?;

    Ok(Json(books.iter().map(contact_views::book).collect()))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Response> {
    let input: AddressBookName = calendar_views::parse_body(&body)?;
    let created = cloud
        .contacts
        .create_book(account.user.id, &input.name)
        .await?;

    Ok((StatusCode::CREATED, Json(contact_views::owned(&created))).into_response())
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<AddressBookView>> {
    let input: AddressBookName = calendar_views::parse_body(&body)?;
    let renamed = cloud
        .contacts
        .rename_book(account.user.id, &book, &input.name)
        .await?;

    Ok(Json(contact_views::owned(&renamed)))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(book): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.contacts.delete_book(account.user.id, &book).await?;

    Ok(StatusCode::NO_CONTENT)
}
