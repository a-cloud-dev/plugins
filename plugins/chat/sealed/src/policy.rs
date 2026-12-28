use matrix_sdk_common::deserialized_responses::{
    DeviceLinkProblem, EncryptionInfo, VerificationLevel, VerificationState,
};
use matrix_sdk_crypto::{
    CollectStrategy, DecryptionSettings, EncryptionSettings, TrustRequirement,
};

#[must_use]
pub fn writing() -> EncryptionSettings {
    EncryptionSettings {
        sharing_strategy: CollectStrategy::IdentityBasedStrategy,
        ..EncryptionSettings::default()
    }
}

#[must_use]
pub fn reading() -> DecryptionSettings {
    DecryptionSettings {
        sender_device_trust_requirement: TrustRequirement::Untrusted,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Trust {
    Vouched,
    Restored,
    Nobody,
}

#[must_use]
pub fn trust(info: &EncryptionInfo) -> Trust {
    match &info.verification_state {
        VerificationState::Verified
        | VerificationState::Unverified(VerificationLevel::UnverifiedIdentity) => Trust::Vouched,
        VerificationState::Unverified(VerificationLevel::None(
            DeviceLinkProblem::InsecureSource,
        )) => Trust::Restored,
        VerificationState::Unverified(_) => Trust::Nobody,
    }
}
