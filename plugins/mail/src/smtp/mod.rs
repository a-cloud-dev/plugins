mod body;
mod command;
mod data;
mod entry;
mod envelope;
mod reply;
mod session;

use std::future::Future;

use acloud::prelude::*;

use crate::proof::{Claim, Proof, Seen};

pub use body::PIECE;
pub use data::Pile;
pub use reply::Reply;
pub use session::{LARGEST, Role, Session, Setup};

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Here,
    Unknown,
    Elsewhere,
    Closed,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Handed {
    pub from: String,
    pub to: Vec<String>,
    pub helo: String,
    pub peer: String,
    pub secure: bool,
    pub proof: Option<Proof>,
    pub pieces: Vec<String>,
    #[serde(with = "crate::wire::packed")]
    pub last: Vec<u8>,
}

pub trait Desk<P> {
    fn may_send_as(&self, person: &P, address: &str) -> impl Future<Output = Result<bool>>;
    fn reach(&self, address: &str) -> impl Future<Output = Result<Reach>>;
    fn piece(&self, bytes: Vec<u8>) -> impl Future<Output = Result<String>>;
    fn prove(&self, claim: &Claim<'_>, seen: &Seen) -> impl Future<Output = Proof>;
    fn take(&self, by: Option<&P>, mail: Handed) -> impl Future<Output = Result<Reply>>;
}

#[cfg(test)]
mod tests;
