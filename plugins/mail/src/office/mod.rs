mod absence;
mod copies;
pub mod errands;
mod forward;
pub mod head;
mod note;
mod post;
mod receive;
mod returned;
mod submit;
pub mod unsigned;

pub use absence::reply;
pub use copies::transfer;
pub use errands::may_post;
pub use forward::forward;
pub use note::{Post, write_to};
pub use post::{
    FAILED, LEAVING, NO_WAY, OFF, Order, PASSWORD, SENT, TOO_MANY, UNKNOWN, UNREACHED, UNSURE,
    WAITING, cancel, draft, leave, parcels, resume, send, settled, shared, withdrawn,
};
pub use receive::{Receiving, append, deliver, joined, receive};
pub use submit::{may_send_as, reach, submit};

#[cfg(test)]
mod errands_tests;
#[cfg(test)]
mod tests;
