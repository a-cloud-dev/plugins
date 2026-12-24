mod absence;
pub mod errands;
mod head;
mod post;
mod receive;
mod returned;
mod submit;

pub use absence::reply;
pub use post::{
    FAILED, OUTSIDE, Order, SENT, TOO_MANY, UNKNOWN, WAITING, cancel, draft, leave, parcels,
    resume, send,
};
pub use receive::{Receiving, append, receive};
pub use submit::{may_send_as, reach, submit};

#[cfg(test)]
mod errands_tests;
#[cfg(test)]
mod tests;
