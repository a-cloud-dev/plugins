use matrix_sdk_crypto::OlmMachine;
use matrix_sdk_crypto::types::requests::{
    AnyIncomingResponse, AnyOutgoingRequest, KeysBackupRequest, OutgoingRequest, ToDeviceRequest,
    UploadSigningKeysRequest,
};
use ruma::TransactionId;
use ruma::api::client::backup::add_backup_keys;
use ruma::api::client::keys::{claim_keys, get_keys, upload_keys, upload_signatures};
use ruma::api::client::to_device::send_event_to_device;
use ruma::api::{IncomingResponse, IncomingResponseExt};
use ruma::exports::http::Response;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::engine::EngineError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Upload,
    Query,
    Claim,
    Device,
    Identity,
    Signatures,
    Backup,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Letter {
    pub id: String,
    pub kind: Kind,
    pub method: String,
    pub path: String,
    pub body: Value,
}

impl Letter {
    fn post(id: &str, kind: Kind, path: &str, body: Value) -> Self {
        Self {
            id: id.to_owned(),
            kind,
            method: "POST".to_owned(),
            path: path.to_owned(),
            body,
        }
    }

    fn put(id: &str, kind: Kind, path: String, body: Value) -> Self {
        Self {
            method: "PUT".to_owned(),
            path,
            ..Self::post(id, kind, "", body)
        }
    }

    pub(crate) fn upload(id: &str, keys: &upload_keys::v3::Request) -> Self {
        let body = json!({
            "device_keys": keys.device_keys,
            "one_time_keys": keys.one_time_keys,
            "fallback_keys": keys.fallback_keys,
        });
        let body = without_nothing(body);
        Self::post(id, Kind::Upload, "keys/upload", body)
    }

    pub(crate) fn claim(id: &str, keys: &claim_keys::v3::Request) -> Self {
        let body = json!({ "one_time_keys": keys.one_time_keys });
        Self::post(id, Kind::Claim, "keys/claim", body)
    }

    pub(crate) fn device(letter: &ToDeviceRequest) -> Self {
        let id = letter.txn_id.as_str();
        let path = format!("sendToDevice/{}/{id}", letter.event_type);
        Self::put(
            id,
            Kind::Device,
            path,
            json!({ "messages": letter.messages }),
        )
    }

    pub(crate) fn identity(keys: &UploadSigningKeysRequest) -> Self {
        let body = json!({
            "master_key": keys.master_key,
            "self_signing_key": keys.self_signing_key,
            "user_signing_key": keys.user_signing_key,
        });
        Self::post("", Kind::Identity, "keys/device_signing/upload", body)
    }

    pub(crate) fn signatures(id: &str, signed: &upload_signatures::v3::Request) -> Self {
        let body = json!(signed.signed_keys);
        Self::post(id, Kind::Signatures, "keys/signatures/upload", body)
    }

    pub(crate) fn backup(id: &str, keys: &KeysBackupRequest) -> Self {
        let path = format!("room_keys/keys?version={}", keys.version);
        Self::put(id, Kind::Backup, path, json!({ "rooms": keys.rooms }))
    }

    pub(crate) fn of(asked: &OutgoingRequest) -> Option<Self> {
        let id = asked.request_id().as_str();
        match asked.request() {
            AnyOutgoingRequest::KeysUpload(keys) => Some(Self::upload(id, keys)),
            AnyOutgoingRequest::KeysQuery(asked) => {
                let body = json!({ "device_keys": asked.device_keys });
                Some(Self::post(id, Kind::Query, "keys/query", body))
            }
            AnyOutgoingRequest::KeysClaim(keys) => Some(Self::claim(id, keys)),
            AnyOutgoingRequest::ToDeviceRequest(letter) => Some(Self::device(letter)),
            AnyOutgoingRequest::SignatureUpload(signed) => Some(Self::signatures(id, signed)),
            AnyOutgoingRequest::RoomMessage(_) => None,
        }
    }
}

fn without_nothing(mut body: Value) -> Value {
    if let Some(fields) = body.as_object_mut() {
        fields.retain(|_, field| !field.is_null());
    }
    body
}

fn read<T: IncomingResponse>(answer: &Value) -> Result<T, EngineError> {
    let body = serde_json::to_vec(answer).map_err(EngineError::of)?;
    T::try_from_http_response(Response::new(body.as_slice())).map_err(EngineError::of)
}

pub(crate) async fn told(
    machine: &OlmMachine,
    (id, kind): (&str, Kind),
    answer: &Value,
) -> Result<(), EngineError> {
    let id = <&TransactionId>::from(id);
    let mark = async |told: AnyIncomingResponse<'_>| {
        let done = machine.mark_request_as_sent(id, told).await;
        done.map_err(EngineError::of)
    };
    match kind {
        Kind::Upload => mark((&read::<upload_keys::v3::Response>(answer)?).into()).await,
        Kind::Query => mark((&read::<get_keys::v3::Response>(answer)?).into()).await,
        Kind::Claim => mark((&read::<claim_keys::v3::Response>(answer)?).into()).await,
        Kind::Device => mark((&send_event_to_device::v3::Response::new()).into()).await,
        Kind::Backup => mark((&read::<add_backup_keys::v3::Response>(answer)?).into()).await,
        Kind::Identity => refused(answer),
        Kind::Signatures => {
            refused(answer)?;
            mark((&read::<upload_signatures::v3::Response>(answer)?).into()).await
        }
    }
}

fn refused(answer: &Value) -> Result<(), EngineError> {
    let failures = answer["failures"].as_object();
    if failures.is_some_and(|failures| !failures.is_empty()) {
        return Err(EngineError::Library("a signature was refused".to_owned()));
    }
    Ok(())
}
