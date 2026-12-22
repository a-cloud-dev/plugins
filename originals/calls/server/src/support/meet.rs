use std::collections::HashMap;

use acloud_api::{GuestRequestView, JoinState, MeetAccess, RoomView};
use acloud_core::Cloud;
use acloud_core::calls::{Admission, AdmissionStatus, Room};
use laravel::prelude::*;

use crate::support::Account;

const GUEST_ADMISSIONS: &str = "meet_admissions";
const GUEST_PREFIX: &str = "guest-";

pub enum Standing {
    Member { identity: String, name: String },
    Guest(Option<Admission>),
}

pub fn room_view(room: &Room, viewer: Option<i64>) -> RoomView {
    RoomView {
        code: room.code.clone(),
        title: room.title.clone(),
        lobby: room.lobby,
        chat: room.chat,
        link: format!("/meet/{}", room.code),
        host: viewer == Some(room.owner_id),
        event_uid: room.event_uid.clone(),
        created_at: room.created_at,
    }
}

pub fn guest_identity(admission: &Admission) -> String {
    format!("{GUEST_PREFIX}{}", admission.id)
}

pub async fn standing(
    cloud: &Cloud,
    session: &Session,
    room: &Room,
    account: Option<&Account>,
) -> acloud_core::Result<Standing> {
    if let Some(account) = account {
        return Ok(Standing::Member {
            identity: account.user.id.to_string(),
            name: account.user.display_name.clone(),
        });
    }
    let known: HashMap<String, i64> = session.get(GUEST_ADMISSIONS).unwrap_or_default();
    let Some(id) = known.get(&room.code) else {
        return Ok(Standing::Guest(None));
    };
    match cloud.calls.admission(room.id, *id).await {
        Ok(admission) => Ok(Standing::Guest(Some(admission))),
        Err(acloud_core::Error::NotFound) => Ok(Standing::Guest(None)),
        Err(error) => Err(error),
    }
}

pub fn remember_guest(session: &Session, room: &Room, admission: &Admission) {
    let mut known: HashMap<String, i64> = session.get(GUEST_ADMISSIONS).unwrap_or_default();
    known.insert(room.code.clone(), admission.id);
    session.put(GUEST_ADMISSIONS, known);
}

pub async fn access(
    cloud: &Cloud,
    room: &Room,
    standing: Standing,
    viewer: Option<i64>,
) -> acloud_core::Result<MeetAccess> {
    match standing {
        Standing::Member { name, .. } => {
            let requests = if viewer == Some(room.owner_id) {
                cloud
                    .calls
                    .pending(room.owner_id, room.id)
                    .await?
                    .into_iter()
                    .map(|waiting| GuestRequestView {
                        id: waiting.id,
                        name: waiting.name,
                        requested_at: waiting.created_at,
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Ok(MeetAccess {
                state: JoinState::Ready,
                name,
                signed_in: true,
                requests,
            })
        }
        Standing::Guest(admission) => {
            let (state, name) = match admission {
                None => (JoinState::NeedsName, String::new()),
                Some(admission) => {
                    let state = match admission.status {
                        AdmissionStatus::Pending => JoinState::Waiting,
                        AdmissionStatus::Admitted => JoinState::Ready,
                        AdmissionStatus::Denied => JoinState::Denied,
                        AdmissionStatus::Expired => JoinState::NeedsName,
                    };
                    (state, admission.name)
                }
            };
            Ok(MeetAccess {
                state,
                name,
                signed_in: false,
                requests: Vec::new(),
            })
        }
    }
}
