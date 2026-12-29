mod absence;
mod copies;
pub mod errands;
mod forward;
mod head;
mod note;
mod post;
mod receive;
mod returned;
mod submit;

pub use absence::reply;
pub use copies::transfer;
pub use forward::forward;
pub use note::{Post, write_to};
pub use post::{
    FAILED, Order, SENT, TOO_MANY, UNKNOWN, WAITING, cancel, draft, leave, parcels, resume, send,
};
pub use receive::{Receiving, append, deliver, joined, receive};
pub use submit::{may_send_as, reach, submit};

#[cfg(test)]
mod errands_tests;
#[cfg(test)]
mod tests;
