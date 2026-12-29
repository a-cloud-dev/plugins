use matrix_sdk_crypto::{OlmMachine, UserIdentity};
use ruma::{OwnedUserId, UserId};
use serde::Serialize;

use crate::engine::EngineError;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub is_vouched: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub person: String,
    pub has_identity: bool,
    pub identity: Option<String>,
    pub is_other: bool,
    pub devices: Vec<Device>,
}

async fn identity(
    machine: &OlmMachine,
    person: &UserId,
) -> Result<Option<UserIdentity>, EngineError> {
    let found = machine.get_identity(person, None).await;
    found.map_err(EngineError::of)
}

fn named(identity: &UserIdentity) -> Option<String> {
    let key = match identity {
        UserIdentity::Own(one) => one.master_key().get_first_key(),
        UserIdentity::Other(one) => one.master_key().get_first_key(),
    };
    key.map(|key| key.to_base64())
}

fn is_other(identity: Option<&UserIdentity>) -> bool {
    match identity {
        Some(UserIdentity::Other(one)) => {
            one.identity_needs_user_approval() || one.has_verification_violation()
        }
        _ => false,
    }
}

pub async fn standing(
    machine: &OlmMachine,
    people: &[OwnedUserId],
) -> Result<Vec<Standing>, EngineError> {
    let mut all = Vec::with_capacity(people.len());
    for person in people {
        let identity = identity(machine, person).await?;
        let devices = machine.get_user_devices(person, None).await;
        let devices = devices.map_err(EngineError::of)?;
        let mut devices: Vec<Device> = devices
            .devices()
            .map(|one| Device {
                id: one.device_id().to_string(),
                is_vouched: one.is_cross_signed_by_owner(),
            })
            .collect();
        devices.sort_by(|one, other| one.id.cmp(&other.id));
        all.push(Standing {
            person: person.to_string(),
            has_identity: identity.is_some(),
            identity: identity.as_ref().and_then(named),
            is_other: is_other(identity.as_ref()),
            devices,
        });
    }
    Ok(all)
}

pub async fn all_ready(machine: &OlmMachine, people: &[OwnedUserId]) -> Result<(), EngineError> {
    for person in people {
        let Some(one) = identity(machine, person).await? else {
            return Err(EngineError::Absent);
        };
        if is_other(Some(&one)) {
            return Err(EngineError::OtherIdentity);
        }
    }
    Ok(())
}

pub async fn accepts(machine: &OlmMachine, person: &UserId) -> Result<(), EngineError> {
    let Some(UserIdentity::Other(one)) = identity(machine, person).await? else {
        return Ok(());
    };
    if one.has_verification_violation() {
        one.withdraw_verification().await.map_err(EngineError::of)?;
    }
    one.pin_current_master_key().await.map_err(EngineError::of)
}
