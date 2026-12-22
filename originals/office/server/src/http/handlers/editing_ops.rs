use acloud_api as api;
use acloud_core::editing::{NewOp, Submit};
use acloud_core::{Cloud, Error};
use axum::body::Bytes;
use laravel::prelude::*;
use serde::de::DeserializeOwned;

use crate::http::{Failure, Result};
use crate::support::Account;

fn body<T: DeserializeOwned>(bytes: &Bytes) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|_| Failure::invalid("body", "invalid_body"))
}

fn throttled(retry_after_ms: u64) -> Response {
    let seconds = retry_after_ms.div_ceil(1000).max(1);
    (
        StatusCode::TOO_MANY_REQUESTS,
        Json(serde_json::json!({ "retryAfterMs": retry_after_ms })),
    )
        .with_header("retry-after", seconds.to_string())
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    bytes: Bytes,
) -> Result<Response> {
    let submit: api::SubmitOps = body(&bytes)?;
    let count = submit.ops.len();
    let ops = submit
        .ops
        .into_iter()
        .map(|op| NewOp {
            client_op_id: op.client_op_id,
            base_seq: op.base_seq,
            command: op.command,
            params: op.params,
        })
        .collect();
    let outcome = cloud
        .editing
        .submit(account.user.id, id, &submit.connection, submit.epoch, ops)
        .await;
    match outcome {
        Ok(Submit::Accepted(done)) => Ok(Json(api::Submitted {
            epoch: done.epoch,
            head: done.head,
            acks: done
                .acks
                .into_iter()
                .map(|(client_op_id, seq)| api::Ack { client_op_id, seq })
                .collect(),
        })
        .into_response()),
        Ok(Submit::Reset { epoch }) => Ok((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "message": "reset", "epoch": epoch })),
        )
            .into_response()),
        Err(Error::Throttled) => Ok(throttled(cloud.editing.retry_after_ms(
            account.user.id,
            id,
            count,
        ))),
        Err(error) => Err(error.into()),
    }
}

pub async fn presence(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    bytes: Bytes,
) -> Result<Response> {
    let update: api::PresenceUpdate = body(&bytes)?;
    let focus = update
        .focus
        .map(|focus| serde_json::to_value(focus).map_err(laravel::Error::from))
        .transpose()?;
    match cloud
        .editing
        .set_focus(account.user.id, id, &update.connection, focus.as_ref())
        .await
    {
        Ok(()) => Ok(StatusCode::NO_CONTENT.into_response()),
        Err(Error::Throttled) => Ok(throttled(100)),
        Err(Error::Invalid { reason, .. }) if reason == "too_large" => {
            Ok(StatusCode::PAYLOAD_TOO_LARGE.into_response())
        }
        Err(error) => Err(error.into()),
    }
}
