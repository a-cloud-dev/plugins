use acloud::prelude::*;

use super::Desk;
use super::reply::Reply;
use super::session::{Flow, Role, Session, WAIT};
use crate::wire::{Wire, unbase64};

const MOST_TRIES: u32 = 3;

type Pair = (String, String);

impl<W: Wire, D: Desk<W::Person>> Session<W, D> {
    pub(super) async fn sign_in(&mut self, how: &str, first: Option<String>) -> Result<Flow> {
        let refusal = match (self.setup.role, self.stream.wire.is_secure(), &self.helo) {
            (Role::Receiving, ..) => Some(Reply::new(502, "5.5.1 Command not implemented")),
            (_, false, _) => Some(Reply::new(538, "5.7.11 Encryption required")),
            (.., None) => Some(Reply::order()),
            _ if self.person.is_some() || self.mail.is_some() => Some(Reply::order()),
            _ if !["PLAIN", "LOGIN"].contains(&how) => {
                Some(Reply::new(504, "5.5.4 Mechanism not supported"))
            }
            _ => None,
        };
        if let Some(refusal) = refusal {
            self.say(&refusal);
            return Ok(Flow::On);
        }
        let found = match how {
            "PLAIN" => self.plain(first).await?,
            _ => self.login(first).await?,
        };
        let Some((name, password)) = found else {
            self.say(&Reply::syntax());
            return Ok(Flow::On);
        };
        if let Ok(person) = self.stream.wire.sign_in(&name, &password).await {
            self.person = Some(person);
            self.stream.calm();
            self.say(&Reply::new(235, "2.7.0 Authentication successful"));
            return Ok(Flow::On);
        }
        self.tries += 1;
        self.say(&Reply::new(535, "5.7.8 Authentication credentials invalid"));
        Ok(match self.tries >= MOST_TRIES {
            true => Flow::End,
            false => Flow::On,
        })
    }

    pub(super) async fn asked(&mut self, question: &str) -> Result<Option<String>> {
        self.stream.say(format!("334 {question}\r\n"));
        let line = self.line(WAIT).await?.unwrap_or_default();
        let text = String::from_utf8(line).unwrap_or_default();
        Ok(Some(text.trim().to_owned()).filter(|text| !text.is_empty() && text != "*"))
    }

    pub(super) async fn plain(&mut self, first: Option<String>) -> Result<Option<Pair>> {
        let first = match first {
            Some(first) => Some(first),
            None => self.asked("").await?,
        };
        let text = first.and_then(|first| unbase64(&first));
        let Some(text) = text else {
            return Ok(None);
        };
        let mut parts = text.split('\0').skip(1);
        let found = parts.next().zip(parts.next());
        Ok(found.map(|(name, password)| (name.to_owned(), password.to_owned())))
    }

    pub(super) async fn login(&mut self, first: Option<String>) -> Result<Option<Pair>> {
        let name = match first {
            Some(first) => Some(first),
            None => self.asked("VXNlcm5hbWU6").await?,
        };
        let Some(name) = name else {
            return Ok(None);
        };
        let password = self.asked("UGFzc3dvcmQ6").await?;
        let read = |text: String| unbase64(&text);
        Ok(read(name).zip(password.and_then(read)))
    }
}
