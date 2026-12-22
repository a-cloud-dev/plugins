use acloud_core::Cloud;
use acloud_core::calls::AdmissionStatus;
use laravel::auth::Auth;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::http::Result;
use crate::support::Account;
use crate::support::meet::{self, Standing};

pub async fn show(
    Params(code): Params<String>,
    auth: Auth<Account>,
    session: Session,
    cloud: Inject<Cloud>,
) -> Result<EventStream> {
    let room = cloud.calls.room(&code).await?;
    let account = auth.user().await?;
    let host = account
        .as_ref()
        .filter(|account| account.user.id == room.owner_id)
        .map(|account| account.user.id);
    let standing = meet::standing(&cloud, &session, &room, account.as_ref()).await?;
    let waiting_for = match &standing {
        Standing::Guest(Some(admission)) => Some(admission.id),
        _ => None,
    };
    let cloud = Cloud::clone(&cloud);

    Ok(EventStream::channel(async move |sender| {
        let mut last = String::new();
        loop {
            let current = cloud.calls.room(&room.code).await?;
            let (digest, finished) = match (host, waiting_for) {
                (Some(owner), _) => {
                    let ids: Vec<i64> = cloud
                        .calls
                        .pending(owner, room.id)
                        .await?
                        .iter()
                        .map(|waiting| waiting.id)
                        .collect();
                    (format!("host:{ids:?}"), false)
                }
                (None, Some(id)) => {
                    let status = cloud.calls.admission(room.id, id).await?.status;
                    (
                        status.as_str().to_owned(),
                        status != AdmissionStatus::Pending,
                    )
                }
                (None, None) => ("member".to_owned(), false),
            };
            let digest = format!("{}:{digest}", current.chat);
            if digest != last {
                sender.send(Json(json!({ "digest": digest }))).await?;
                last = digest;
            }
            if finished {
                return Ok(());
            }
            task::sleep(1.seconds()).await;
        }
    }))
}
