mod body;
mod command;
mod data;
mod entry;
mod envelope;
mod reply;
mod session;

use std::future::Future;

use acloud::prelude::*;

pub use reply::Reply;
pub use session::{Role, Session, Setup};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Here,
    Unknown,
    Elsewhere,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Handed {
    pub from: String,
    pub to: Vec<String>,
    pub helo: String,
    pub peer: String,
    pub secure: bool,
    pub pieces: Vec<String>,
    pub last: Vec<u8>,
}

pub trait Desk {
    type Person: Clone;

    fn sign_in(&self, name: &str, password: &str) -> impl Future<Output = Result<Self::Person>>;
    fn may_send_as(
        &self,
        person: &Self::Person,
        address: &str,
    ) -> impl Future<Output = Result<bool>>;
    fn reach(&self, address: &str) -> impl Future<Output = Result<Reach>>;
    fn piece(&self, bytes: Vec<u8>) -> impl Future<Output = Result<String>>;
    fn take(&self, by: Option<&Self::Person>, mail: Handed) -> impl Future<Output = Result<Reply>>;
    fn known(&self);
}

#[cfg(test)]
mod tests;
