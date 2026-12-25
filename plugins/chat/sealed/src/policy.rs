use matrix_sdk_common::deserialized_responses::{
    EncryptionInfo, VerificationLevel, VerificationState,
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

#[must_use]
pub fn is_vouched_for(info: &EncryptionInfo) -> bool {
    matches!(
        info.verification_state,
        VerificationState::Verified
            | VerificationState::Unverified(VerificationLevel::UnverifiedIdentity)
    )
}
