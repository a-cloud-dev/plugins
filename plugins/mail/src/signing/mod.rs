mod keys;
pub mod pages;
mod records;
mod seal;
pub mod tables;
mod view;
mod zones;

pub use records::look;
pub use seal::seal;
pub use tables::Found;
pub use view::{Alarm, SigningView, alarm, view};
pub use zones::{Asked, next, settle, topic};

use acloud::ErrorKind;
use acloud::directory;
use acloud::prelude::*;

const NO_GROUP: &str = "0";

pub fn is_administrator() -> Result<bool> {
    match directory::members(NO_GROUP, None, 1) {
        Err(error) if error.kind() == ErrorKind::Denied => Ok(false),
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(true),
    }
}
