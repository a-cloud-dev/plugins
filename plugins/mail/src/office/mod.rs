mod absence;
mod head;
mod post;
mod receive;

pub use absence::reply;
pub use post::{
    FAILED, OUTSIDE, Order, SENT, WAITING, cancel, draft, leave, parcels, resume, send,
};
pub use receive::{Receiving, receive};

#[cfg(test)]
mod tests;
