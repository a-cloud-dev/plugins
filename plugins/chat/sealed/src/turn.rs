use matrix_sdk_common::deserialized_responses::EncryptionInfo;
use matrix_sdk_crypto::vodozemac::megolm::MegolmMessage;
use serde_json::{Value, json};

pub fn of(info: &EncryptionInfo, event: &Value) -> Option<Value> {
    let sealed = event["content"]["ciphertext"].as_str()?;
    let index = MegolmMessage::from_base64(sealed).ok()?.message_index();
    Some(json!({ "session": info.session_id()?, "index": index }))
}
