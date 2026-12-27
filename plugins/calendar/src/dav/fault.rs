use acloud_dav::Refusal;

use crate::store::Fault;

impl From<Fault> for Refusal {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::NotFound => Self::not_found(),
            Fault::Denied(reason) => Self::forbidden(reason),
            Fault::Changed => Self::precondition("The object is not in the expected state"),
            Fault::Exists => Self::not_allowed("The resource you tried to create already exists"),
            Fault::UidTaken(uid) => Self::conflict(format!(
                "The UID {uid} is already used by another object (no-uid-conflict)"
            )),
            Fault::Full => Self::full("Insufficient storage"),
            Fault::TooLarge => Self::too_large(crate::store::LARGEST_EVENT),
            Fault::Invalid(reason) => Self::bad_request(reason),
            Fault::Platform(error) => error.into(),
        }
    }
}
