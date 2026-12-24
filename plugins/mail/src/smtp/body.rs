use std::time::Duration;

use acloud::prelude::*;

use super::data::{Body, Breaks, Pile};
use super::reply::Reply;
use super::session::{Flow, LARGEST, Role, Session};
use super::{Desk, Handed};
use crate::proof::{Claim, Seen, Witness};
use crate::wire::{Next, Wire};

pub const PIECE: usize = 256 * 1024;
const DATA_WAIT: Duration = Duration::from_secs(180);

impl<W: Wire, D: Desk<W::Person>> Session<W, D> {
    fn pile(&self) -> Pile {
        let is_watched = self.setup.role == Role::Receiving;
        Pile {
            witness: is_watched.then(Witness::default),
            ..Pile::default()
        }
    }

    pub(super) async fn data(&mut self) -> Result<Flow> {
        if let Some(refusal) = self.gate() {
            self.say(&refusal);
            return Ok(Flow::On);
        }
        match &self.mail {
            None => {
                self.say(&Reply::order());
                return Ok(Flow::On);
            }
            Some(mail) if mail.to.is_empty() => {
                self.say(&Reply::new(554, "5.5.1 No valid recipients"));
                return Ok(Flow::On);
            }
            Some(_) => {}
        }
        self.stream
            .say("354 Start mail input; end with <CRLF>.<CRLF>\r\n");
        let mut body = Body::new();
        let mut pile = self.pile();
        loop {
            let held = self.stream.held();
            let before = pile.open.len();
            let done = body.feed(held, &mut pile.open);
            let used = done.unwrap_or(held.len());
            self.stream.used(used);
            pile.size += pile.open.len() - before;
            pile.heard(before);
            if pile.size > LARGEST {
                pile = Pile {
                    size: pile.size,
                    ..Pile::default()
                };
            }
            self.stow(&mut pile).await?;
            if done.is_some() {
                break;
            }
            if !self.more().await? {
                return Ok(Flow::End);
            }
        }
        self.hand_over(pile, body.is_broken).await?;
        Ok(Flow::On)
    }

    pub(super) async fn more(&mut self) -> Result<bool> {
        match self.stream.fill(DATA_WAIT).await? {
            Next::Found(()) => Ok(true),
            Next::Gone => Ok(false),
            _ => {
                self.say(&Reply::new(421, "4.4.2 Timeout while receiving data"));
                Ok(false)
            }
        }
    }

    pub(super) async fn stow(&mut self, pile: &mut Pile) -> Result<()> {
        while pile.open.len() >= PIECE {
            let rest = pile.open.split_off(PIECE);
            let full = std::mem::replace(&mut pile.open, rest);
            pile.pieces.push(self.desk.piece(full).await?);
        }
        Ok(())
    }

    pub(super) async fn chunk(&mut self, size: usize, is_last: bool) -> Result<Flow> {
        let has_people = self.mail.as_ref().is_some_and(|mail| !mail.to.is_empty());
        let open = self.mail.as_mut().and_then(|mail| mail.chunks.take());
        let (mut pile, mut breaks) = open.unwrap_or_else(|| (self.pile(), Breaks::default()));
        let is_welcome = self.gate().is_none() && has_people;
        if size > LARGEST || pile.size.saturating_add(size) > LARGEST {
            self.say(&Reply::too_big());
            return Ok(Flow::End);
        }
        let mut left = size;
        while left > 0 {
            if self.stream.held().is_empty() && !self.more().await? {
                return Ok(Flow::End);
            }
            let held = self.stream.held();
            let some = &held[..held.len().min(left)];
            let count = some.len();
            if is_welcome {
                breaks.feed(some);
                let before = pile.open.len();
                pile.open.extend_from_slice(some);
                pile.heard(before);
            }
            self.stream.used(count);
            left -= count;
            pile.size += count;
            self.stow(&mut pile).await?;
        }
        if !is_welcome {
            self.say(&Reply::order());
            return Ok(Flow::On);
        }
        if is_last {
            self.hand_over(pile, breaks.is_broken).await?;
            return Ok(Flow::On);
        }
        if let Some(mail) = self.mail.as_mut() {
            mail.chunks = Some((pile, breaks));
        }
        self.say(&Reply::new(250, &format!("2.0.0 {size} octets received")));
        Ok(Flow::On)
    }

    pub(super) async fn hand_over(&mut self, pile: Pile, is_broken: bool) -> Result<()> {
        let Some(mail) = self.mail.take() else {
            self.say(&Reply::order());
            return Ok(());
        };
        self.mails += 1;
        self.stream.calm();
        if pile.size > LARGEST {
            self.say(&Reply::too_big());
            return Ok(());
        }
        if is_broken {
            self.say(&Reply::new(
                554,
                "5.6.0 Bare line feed or carriage return in the message",
            ));
            return Ok(());
        }
        let helo = self.helo.clone().unwrap_or_default();
        let peer = self.stream.wire.peer().to_owned();
        let seen: Option<Seen> = pile.witness.map(Witness::end);
        let proof = match &seen {
            Some(seen) => {
                let claim = Claim::new(&peer, &helo, &mail.from);
                Some(self.desk.prove(&claim, seen).await)
            }
            None => None,
        };
        let handed = Handed {
            from: mail.from,
            to: mail.to,
            helo,
            peer,
            proof,
            secure: self.stream.wire.is_secure(),
            pieces: pile.pieces,
            last: pile.open,
        };
        let reply = self.desk.take(self.person.as_ref(), handed).await;
        self.say(&reply.unwrap_or_else(|_| Reply::later()));
        Ok(())
    }
}
