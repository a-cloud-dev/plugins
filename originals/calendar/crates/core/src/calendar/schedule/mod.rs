mod address;
mod compare;
mod deliver;
mod guard;
mod inbox;
mod notify;

pub(super) use notify::{day_of, link};
mod prepare;

pub use address::{full, is_one_of, key_of, keys_of_user, plain};
pub use inbox::Message;

#[derive(Clone, Debug)]
pub enum Delivery {
    Request {
        to: i64,
        uid: String,
        data: String,
        is_new: bool,
        who: String,
    },
    Cancel {
        to: i64,
        uid: String,
        data: String,
        who: String,
    },
    Reply {
        organizer: i64,
        from_keys: Vec<String>,
        uid: String,
        status: String,
        title: String,
        day: Option<String>,
        who: String,
    },
}

#[derive(Clone, Debug)]
pub struct Prepared {
    pub text: Option<String>,
    pub deliveries: Vec<Delivery>,
    pub not_notified: Vec<String>,
}

pub(super) use guard::attendee_guard;
