use super::reply::Reply;
use super::session::{Handled, Session, Stop};
use crate::gate::ports;
use crate::smtp::LARGEST;
use crate::wire::{Wire, unbase64};

const MOST_TRIES: u32 = 3;
const LONGEST_ANSWER: usize = 8 * 1024;
const ABLE: &str = "SASL-IR ID ENABLE IDLE NAMESPACE UIDPLUS MOVE CONDSTORE QRESYNC LITERAL- \
    SPECIAL-USE LIST-EXTENDED LIST-STATUS ESEARCH UNSELECT CHILDREN STATUS=SIZE";

impl Session {
    pub(super) fn capabilities(&self) -> String {
        let entry = match (&self.person, self.stream.wire.is_secure()) {
            (Some(_), _) => "",
            (None, true) => " AUTH=PLAIN",
            (None, false) => " STARTTLS LOGINDISABLED",
        };
        format!("IMAP4rev1{entry} {ABLE} APPENDLIMIT={LARGEST}")
    }

    pub(super) fn capability(&mut self) -> Reply {
        let line = format!("* CAPABILITY {}\r\n", self.capabilities());
        self.stream.say(line);
        Reply::ok("CAPABILITY completed")
    }

    pub(super) fn enable(&mut self, names: &[String]) -> Reply {
        let mut line = "* ENABLED".to_owned();
        for name in names {
            let is_new = match name.as_str() {
                "CONDSTORE" => !std::mem::replace(&mut self.enabled.condstore, true),
                "QRESYNC" => {
                    self.enabled.condstore = true;
                    !std::mem::replace(&mut self.enabled.qresync, true)
                }
                _ => false,
            };
            if is_new {
                line.push(' ');
                line.push_str(name);
            }
        }
        line.push_str("\r\n");
        self.stream.say(line);
        Reply::ok("ENABLE completed")
    }

    pub(super) async fn start_tls(&mut self, tag: &str) -> Handled {
        if self.stream.wire.is_secure() {
            return Ok(Reply::bad("this connection is encrypted already"));
        }
        if !self.stream.held().is_empty() {
            return Err(Stop::Bye("data received before the encryption"));
        }
        let mut last = Vec::new();
        Reply::ok("Begin TLS negotiation now").write(&mut last, tag);
        self.stream.secure(&last).await?;
        Err(Stop::Secured)
    }

    pub(super) async fn login(&mut self, name: &str, password: &str) -> Handled {
        if !self.stream.wire.is_secure() {
            return Ok(Reply::no_code(
                "PRIVACYREQUIRED",
                "encryption is required first",
            ));
        }
        let Ok(person) = self.stream.wire.sign_in(name, password).await else {
            self.tries += 1;
            if self.tries >= MOST_TRIES {
                return Err(Stop::Bye("too many attempts to sign in"));
            }
            return Ok(Reply::no_code(
                "AUTHENTICATIONFAILED",
                "name or app password is wrong",
            ));
        };
        self.person = Some(person);
        self.ask(ports::welcome()).await?;
        let code = format!("CAPABILITY {}", self.capabilities());
        Ok(Reply::ok_code(code, "signed in"))
    }

    pub(super) async fn authenticate(&mut self, how: &str, initial: Option<String>) -> Handled {
        if how != "PLAIN" {
            return Ok(Reply::no("only PLAIN is known"));
        }
        if !self.stream.wire.is_secure() {
            return self.login("", "").await;
        }
        let answer = match initial {
            Some(answer) => answer,
            None => {
                self.stream.say("+ \r\n");
                let line = self.plain_line(LONGEST_ANSWER, self.wait()).await?;
                String::from_utf8_lossy(&line).into_owned()
            }
        };
        let text = unbase64(&answer).unwrap_or_default();
        match text.split('\0').collect::<Vec<_>>().as_slice() {
            ["", name, password] => self.login(name, password).await,
            [as_whom, name, password] if as_whom == name => self.login(name, password).await,
            _ => Ok(Reply::bad("this answer cannot be read")),
        }
    }
}
