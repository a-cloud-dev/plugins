use matrix_sdk_crypto::olm::{
    PickledAccount, PickledCrossSigningIdentity, PickledInboundGroupSession,
    PickledOutboundGroupSession, PickledSession,
};
use matrix_sdk_crypto::store::types::{
    BackupDecryptionKey, DehydratedDeviceKey, RoomKeyWithheldEntry, RoomPendingKeyBundleDetails,
    RoomSettings, StoredRoomKeyBundleData, TrackedUser,
};
use matrix_sdk_crypto::{DeviceData, GossipRequest, UserIdentityData};
use ruma::OwnedRoomId;
use serde::{Deserialize, Serialize};

use crate::shelf::Change;
use crate::store::StoreError;

pub const AREA: &str = "keys/";
pub const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
pub enum Record {
    Format(u32),
    Age(u64),
    Account(Box<PickledAccount>),
    Identity(PickledCrossSigningIdentity),
    BackupVersion(String),
    BackupKey(BackupDecryptionKey),
    Dehydration(DehydratedDeviceKey),
    Token(String),
    Session(Box<PickledSession>),
    Heard {
        sender_key: String,
        hash: String,
    },
    Inbound {
        backed_up_to: Option<String>,
        pickle: Box<PickledInboundGroupSession>,
    },
    Outbound(Box<PickledOutboundGroupSession>),
    Request(Box<GossipRequest>),
    Person(UserIdentityData),
    Device(DeviceData),
    Tracked(TrackedUser),
    Withheld {
        room: OwnedRoomId,
        session: String,
        entry: RoomKeyWithheldEntry,
    },
    Settings {
        room: OwnedRoomId,
        settings: RoomSettings,
    },
    Secrets {
        name: String,
        secrets: Vec<String>,
    },
    Bundle(StoredRoomKeyBundleData),
    Fetched(OwnedRoomId),
    Pending {
        room: OwnedRoomId,
        details: RoomPendingKeyBundleDetails,
    },
    Custom {
        key: String,
        value: Vec<u8>,
    },
}

impl Change {
    pub(crate) fn keep(&mut self, name: String, record: &Record) -> Result<(), StoreError> {
        let bytes = serde_json::to_vec(record)?;
        self.put.insert(name, bytes);
        Ok(())
    }
}

pub fn age_name() -> String {
    name("age", &[])
}

pub fn name(kind: &str, parts: &[&str]) -> String {
    let mut name = format!("{AREA}{kind}");
    for part in parts {
        name.push(' ');
        name.push_str(part);
    }
    name
}
