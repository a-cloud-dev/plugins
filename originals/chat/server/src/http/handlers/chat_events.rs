use std::time::Duration;

use acloud_matrix::Matrix;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use serde_json::json;

use crate::http::Result;
use crate::support::Account;

const PARK: Duration = Duration::from_secs(25);

#[laravel::query]
pub struct Watched {
    room: Option<String>,
}

pub async fn digest(
    matrix: &Matrix,
    user_id: i64,
    open: Option<&str>,
) -> acloud_core::Result<String> {
    let chat = &matrix.cloud.chat;
    let rooms = chat.rooms_of_user(user_id, None, 500, 0).await?;
    let mut parts: Vec<String> = Vec::new();
    for room in &rooms {
        let typing = matrix.typing_in(&room.room_id).len();
        parts.push(format!(
            "{}:{}:{}:{typing}",
            room.room_id, room.membership, room.latest_pos
        ));
    }
    parts.push(chat.unread_total(user_id).await?.to_string());
    if let Some(room) = open
        && let Ok(receipts) = chat.room_receipts(room, user_id).await
    {
        parts.push(
            receipts
                .iter()
                .map(|receipt| receipt.stream_pos)
                .max()
                .unwrap_or(0)
                .to_string(),
        );
    }
    Ok(parts.join("|"))
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Query(watched): Query<Watched>,
    matrix: Inject<Matrix>,
) -> Result<EventStream> {
    let matrix = Matrix::clone(&matrix);
    let user_id = account.user.id;

    Ok(EventStream::channel(async move |sender| {
        let mut last = String::new();
        loop {
            let watch = matrix.watch(user_id);
            let current = digest(&matrix, user_id, watched.room.as_deref()).await?;
            if current != last {
                sender.send(Json(json!({ "digest": current }))).await?;
                last = current;
            }
            watch.wait(PARK).await;
        }
    }))
}
