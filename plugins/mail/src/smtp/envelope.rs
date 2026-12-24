use acloud::prelude::*;

use super::reply::Reply;
use super::session::{LARGEST, Mail, Role, Session};
use super::{Desk, Reach};
use crate::store::parse_address;
use crate::wire::Wire;

const MOST_RECIPIENTS: usize = 100;
const MOST_MAILS: usize = 50;
const MOST_REFUSED: u32 = 5;

impl<W: Wire, D: Desk<W::Person>> Session<W, D> {
    pub(super) fn gate(&self) -> Option<Reply> {
        let is_sending = self.setup.role == Role::Sending;
        if is_sending && !self.stream.wire.is_secure() {
            return Some(Reply::new(530, "5.7.0 Must issue a STARTTLS command first"));
        }
        if self.helo.is_none() {
            return Some(Reply::order());
        }
        (is_sending && self.person.is_none())
            .then(|| Reply::new(530, "5.7.0 Authentication required"))
    }

    pub(super) async fn mail(&mut self, from: String, size: usize) -> Result<Reply> {
        if let Some(refusal) = self.gate() {
            return Ok(refusal);
        }
        if self.mail.is_some() {
            return Ok(Reply::order());
        }
        if self.mails >= MOST_MAILS {
            return Ok(Reply::new(421, "4.7.0 Too many messages in this session"));
        }
        if size > LARGEST {
            return Ok(Reply::too_big());
        }
        let sender = match parse_address(&from) {
            Some(found) => found.text(),
            None if from.is_empty() => String::new(),
            None => return Ok(Reply::new(501, "5.1.7 Invalid sender address")),
        };
        if let Some(person) = &self.person {
            let is_own = !sender.is_empty() && self.desk.may_send_as(person, &sender).await?;
            if !is_own {
                return Ok(Reply::new(
                    553,
                    "5.7.1 Sender address rejected: not owned by you",
                ));
            }
        }
        self.mail = Some(Mail {
            from: sender,
            to: Vec::new(),
            chunks: None,
        });
        Ok(Reply::new(250, "2.1.0 Sender OK"))
    }

    pub(super) async fn to(&mut self, address: &str) -> Result<Reply> {
        let Some(mail) = self.mail.as_mut() else {
            return Ok(Reply::order());
        };
        if mail.to.len() >= MOST_RECIPIENTS {
            return Ok(Reply::new(452, "4.5.3 Too many recipients"));
        }
        let whole = match address.eq_ignore_ascii_case("postmaster") {
            true => format!("postmaster@{}", self.setup.host),
            false => address.to_owned(),
        };
        let Some(found) = parse_address(&whole) else {
            return Ok(self.refuse(Reply::new(501, "5.1.3 Invalid recipient address")));
        };
        let reach = match self.desk.reach(&found.text()).await {
            Ok(reach) => reach,
            Err(_) => return Ok(Reply::later()),
        };
        match (reach, self.setup.role) {
            (Reach::Here, _) | (Reach::Elsewhere, Role::Sending) => {
                mail.to.push(found.text());
                self.stream.wire.known();
                Ok(Reply::new(250, "2.1.5 Recipient OK"))
            }
            (Reach::Closed, _) => {
                Ok(self.refuse(Reply::new(550, "5.4.4 Other servers cannot be reached yet")))
            }
            (Reach::Unknown, _) => Ok(self.refuse(Reply::new(550, "5.1.1 Mailbox unavailable"))),
            _ => Ok(self.refuse(Reply::new(554, "5.7.1 Relay access denied"))),
        }
    }

    pub(super) fn refuse(&mut self, reply: Reply) -> Reply {
        self.refused += 1;
        match self.refused >= MOST_REFUSED {
            true => Reply::new(421, "4.7.0 Too many failed recipients"),
            false => reply,
        }
    }
}
