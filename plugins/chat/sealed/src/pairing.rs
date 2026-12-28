use std::sync::{Mutex, PoisonError};

use matrix_sdk_crypto::store::types::BackupDecryptionKey;
use matrix_sdk_crypto::types::requests::OutgoingVerificationRequest;
use matrix_sdk_crypto::{
    OlmMachine, Sas, SasState, UserIdentity, Verification, VerificationRequest,
    VerificationRequestState,
};
use ruma::events::key::verification::VerificationMethod;
use ruma::events::secret::request::SecretName;
use serde::Serialize;

use crate::engine::EngineError;
use crate::letters::Letter;

const SIGNS: [VerificationMethod; 1] = [VerificationMethod::SasV1];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Waiting,
    Asked,
    Compare,
    Confirmed,
    Done,
    Ended,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sign {
    pub sign: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pairing {
    pub id: String,
    pub stage: Stage,
    pub is_mine: bool,
    pub signs: Vec<Sign>,
}

fn letter(asked: OutgoingVerificationRequest) -> Option<Letter> {
    match asked {
        OutgoingVerificationRequest::ToDevice(one) => Some(Letter::device(&one)),
        OutgoingVerificationRequest::InRoom(_) => None,
    }
}

fn sas_of(request: &VerificationRequest) -> Option<Sas> {
    match request.state() {
        VerificationRequestState::Transitioned {
            verification: Verification::SasV1(sas),
            ..
        } => Some(*sas),
        _ => None,
    }
}

fn stage(request: &VerificationRequest) -> Stage {
    if request.is_done() {
        return Stage::Done;
    }
    if request.is_cancelled() || request.timed_out() {
        return Stage::Ended;
    }
    match sas_of(request).map(|sas| sas.state()) {
        Some(SasState::KeysExchanged { .. }) => Stage::Compare,
        Some(SasState::Confirmed) => Stage::Confirmed,
        Some(SasState::Done { .. }) => Stage::Done,
        Some(SasState::Cancelled(_)) => Stage::Ended,
        Some(_) => Stage::Waiting,
        None if matches!(request.state(), VerificationRequestState::Requested { .. }) => {
            Stage::Asked
        }
        None => Stage::Waiting,
    }
}

fn found(machine: &OlmMachine, id: &str) -> Result<VerificationRequest, EngineError> {
    let found = machine.get_verification_request(machine.user_id(), id);
    found.ok_or_else(|| EngineError::of("the other device asks no more"))
}

fn shown(request: &VerificationRequest) -> Pairing {
    let stage = stage(request);
    let signs = sas_of(request).and_then(|sas| sas.emoji());
    let signs = signs.filter(|_| matches!(stage, Stage::Compare | Stage::Confirmed));
    let signs = signs.into_iter().flatten().map(|one| Sign {
        sign: one.symbol,
        name: one.description,
    });
    Pairing {
        id: request.flow_id().as_str().to_owned(),
        stage,
        is_mine: request.we_started(),
        signs: signs.collect(),
    }
}

#[derive(Default)]
pub struct Watched(Mutex<Vec<VerificationRequest>>);

impl Watched {
    pub fn look(&self, machine: &OlmMachine) -> Vec<Pairing> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for request in machine.get_verification_requests(machine.user_id()) {
            if !held.iter().any(|one| one.flow_id() == request.flow_id()) {
                held.push(request);
            }
        }
        held.iter().map(shown).collect()
    }
}

pub async fn asks(machine: &OlmMachine) -> Result<Vec<Letter>, EngineError> {
    let me = machine.get_identity(machine.user_id(), None).await;
    let Some(UserIdentity::Own(me)) = me.map_err(EngineError::of)? else {
        return Err(EngineError::of("the identity is not there"));
    };
    let asked = me.request_verification_with_methods(SIGNS.to_vec()).await;
    let (_, asked) = asked.map_err(EngineError::of)?;
    Ok(letter(asked).into_iter().collect())
}

pub fn agrees(machine: &OlmMachine, id: &str) -> Result<Vec<Letter>, EngineError> {
    let agreed = found(machine, id)?.accept_with_methods(SIGNS.to_vec());
    Ok(agreed.and_then(letter).into_iter().collect())
}

pub fn ends(machine: &OlmMachine, id: &str) -> Result<Vec<Letter>, EngineError> {
    let ended = found(machine, id)?.cancel();
    Ok(ended.and_then(letter).into_iter().collect())
}

pub async fn goes_on(machine: &OlmMachine) -> Result<Vec<Letter>, EngineError> {
    let mut letters = Vec::new();
    for request in machine.get_verification_requests(machine.user_id()) {
        if request.is_done() || request.is_cancelled() {
            continue;
        }
        if request.we_started() && matches!(request.state(), VerificationRequestState::Ready { .. })
        {
            let begun = request.start_sas().await.map_err(EngineError::of)?;
            letters.extend(begun.and_then(|(_, asked)| letter(asked)));
        }
        if let Some(sas) = sas_of(&request).filter(|sas| !sas.we_started()) {
            letters.extend(sas.accept().and_then(letter));
        }
    }
    Ok(letters)
}

pub async fn matches(machine: &OlmMachine, id: &str) -> Result<Vec<Letter>, EngineError> {
    let Some(sas) = sas_of(&found(machine, id)?) else {
        return Err(EngineError::of("there is nothing to compare"));
    };
    let (asked, signed) = sas.confirm().await.map_err(EngineError::of)?;
    let signed = signed.map(|one| Letter::signatures("", &one));
    Ok(asked.into_iter().filter_map(letter).chain(signed).collect())
}

pub async fn misses_secrets(machine: &OlmMachine) -> Result<bool, EngineError> {
    let asked = machine.query_missing_secrets_from_other_sessions().await;
    asked.map_err(EngineError::of)
}

pub async fn given_backup(
    machine: &OlmMachine,
) -> Result<Option<BackupDecryptionKey>, EngineError> {
    let name = SecretName::RecoveryKey;
    let given = machine.store().get_secrets_from_inbox(&name).await;
    let given = given.map_err(EngineError::of)?;
    let mut keys = given
        .iter()
        .rev()
        .filter_map(|one| BackupDecryptionKey::from_base64(one).ok());
    Ok(keys.next())
}
