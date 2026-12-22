use acloud_api::{BirthdayRange, BirthdayView};
use acloud_core::Cloud;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;

#[laravel::query]
pub struct Window {
    from: String,
    to: String,
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(window): Query<Window>,
    cloud: Inject<Cloud>,
) -> Result<Json<BirthdayRange>> {
    let found = cloud
        .contacts
        .birthdays(account.user.id, &window.from, &window.to)
        .await?;
    let birthdays = found
        .iter()
        .map(|entry| BirthdayView {
            id: entry.id.clone(),
            uid: entry.uid.clone(),
            address_book_id: entry.address_book_id.clone(),
            name: entry.name.clone(),
            date: entry.date.to_string(),
            age: entry.age(),
        })
        .collect();

    Ok(Json(BirthdayRange { birthdays }))
}
