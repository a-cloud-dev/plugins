use acloud_dav::{CARDDAV, Name, Refusal};

use crate::shelf::{Fault, LARGEST_CARD};

const UID_TAKEN: Name = Name::new(CARDDAV, "card:no-uid-conflict");
const TOO_LARGE: Name = Name::new(CARDDAV, "card:max-resource-size");
const NOT_A_CARD: Name = Name::new(CARDDAV, "card:valid-address-data");

impl From<Fault> for Refusal {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Missing => Self::not_found(),
            Fault::Denied(reason) => Self::forbidden(reason),
            Fault::Changed => Self::precondition("The contact is not in the expected state"),
            Fault::Exists => Self::not_allowed("The resource you tried to create already exists"),
            Fault::UidTaken(uid) => {
                Self::conflict(format!("The UID {uid} is already used by another contact"))
                    .naming(UID_TAKEN)
            }
            Fault::Full(reason) => Self::full(reason),
            Fault::TooLarge => too_large(),
            Fault::Invalid(reason) => Self::bad_request(reason).naming(NOT_A_CARD),
            Fault::Platform(error) => error.into(),
        }
    }
}

pub fn too_large() -> Refusal {
    Refusal::too_large(LARGEST_CARD).naming(TOO_LARGE)
}
