mod absence;
mod head;
mod post;
mod receive;
mod submit;

pub use absence::reply;
pub use post::{
    FAILED, OUTSIDE, Order, SENT, WAITING, cancel, draft, leave, parcels, resume, send,
};
pub use receive::{Receiving, append, receive};
pub use submit::{may_send_as, reach, submit};

#[cfg(test)]
mod tests;
