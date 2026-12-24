use std::time::Duration;

use acloud::prelude::*;

use super::Desk;
use super::command::{self, Command};
use super::data::{Breaks, Pile};
use super::reply::{Reply, lines};
use crate::wire::{Next, Stream, Wire};

pub const LARGEST: usize = 50 * 1024 * 1024;
const LONGEST_LINE: usize = 4096;
const MOST_MISTAKES: u32 = 50;
const MOST_COMMANDS: u32 = 2_000;
const FIRST_WAIT: Duration = Duration::from_secs(30);
pub(super) const WAIT: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Receiving,
    Sending,
}

#[derive(Clone)]
pub struct Setup {
    pub host: String,
    pub role: Role,
    pub can_secure: bool,
}

pub(super) struct Mail {
    pub(super) from: String,
    pub(super) to: Vec<String>,
    pub(super) chunks: Option<(Pile, Breaks)>,
}

pub struct Session<W: Wire, D> {
    pub(super) setup: Setup,
    pub(super) stream: Stream<W>,
    pub(super) desk: D,
    pub(super) helo: Option<String>,
    pub(super) person: Option<W::Person>,
    pub(super) mail: Option<Mail>,
    pub(super) mails: usize,
    pub(super) refused: u32,
    pub(super) tries: u32,
    pub(super) mistakes: u32,
}

pub(super) enum Flow {
    On,
    End,
}

impl<W: Wire, D: Desk<W::Person>> Session<W, D> {
    pub fn new(wire: W, desk: D, setup: Setup) -> Self {
        Self {
            setup,
            stream: Stream::new(wire),
            desk,
            helo: None,
            person: None,
            mail: None,
            mails: 0,
            refused: 0,
            tries: 0,
            mistakes: 0,
        }
    }

    pub(super) fn say(&mut self, reply: &Reply) {
        if reply.code >= 500 {
            self.mistakes += 1;
        }
        self.stream.say(reply.line());
    }

    pub async fn run(mut self) -> Result<()> {
        let greeting = format!("{} ESMTP", self.setup.host);
        self.stream.say(format!("220 {greeting}\r\n"));
        for _ in 0..MOST_COMMANDS {
            if self.mistakes >= MOST_MISTAKES {
                self.say(&Reply::new(421, "4.7.0 Too many mistakes"));
                break;
            }
            let wait = if self.helo.is_none() {
                FIRST_WAIT
            } else {
                WAIT
            };
            let Some(line) = self.line(wait).await? else {
                break;
            };
            if let Flow::End = self.answer(&line).await? {
                break;
            }
        }
        self.stream.flush().await
    }

    pub(super) async fn line(&mut self, wait: Duration) -> Result<Option<Vec<u8>>> {
        let line = match self.stream.line(LONGEST_LINE, wait).await? {
            Next::Found(line) => line,
            Next::TooLong => {
                self.say(&Reply::new(500, "5.5.2 Line too long"));
                return Ok(None);
            }
            Next::Late => {
                self.say(&Reply::new(421, "4.4.2 Timeout waiting for a command"));
                return Ok(None);
            }
            Next::Gone => return Ok(None),
        };
        let inside = line.strip_suffix(b"\r\n");
        if inside.is_none_or(|inside| inside.contains(&b'\r')) {
            self.say(&Reply::new(500, "5.5.2 Bare line feed or carriage return"));
            return Ok(None);
        }
        Ok(Some(line))
    }

    async fn answer(&mut self, line: &[u8]) -> Result<Flow> {
        let command = match command::read(line) {
            Ok(command) => command,
            Err(reply) => {
                self.say(&reply);
                return Ok(Flow::On);
            }
        };
        let is_open = self.mail.as_ref().is_some_and(|mail| mail.chunks.is_some());
        if is_open
            && !matches!(
                command,
                Command::Chunk { .. } | Command::Quit | Command::Reset
            )
        {
            self.mail = None;
            self.say(&Reply::order());
            return Ok(Flow::On);
        }
        let reply = match command {
            Command::Hello { host, extended } => {
                self.hello(host, extended);
                return Ok(Flow::On);
            }
            Command::Mail { from, size } => self.mail(from, size).await?,
            Command::To(address) => self.to(&address).await?,
            Command::Data => return self.data().await,
            Command::Chunk { size, is_last } => return self.chunk(size, is_last).await,
            Command::SignIn { how, first } => return self.sign_in(&how, first).await,
            Command::Secure => return self.secure().await,
            Command::Reset => {
                self.mail = None;
                Reply::ok()
            }
            Command::Nothing => Reply::ok(),
            Command::Ask => Reply::new(252, "2.5.0 Send some mail, it will be tried"),
            Command::Quit => {
                self.say(&Reply::new(221, "2.0.0 Bye"));
                return Ok(Flow::End);
            }
        };
        self.say(&reply);
        Ok(match reply.code {
            421 => Flow::End,
            _ => Flow::On,
        })
    }

    fn hello(&mut self, host: String, extended: bool) {
        self.mail = None;
        let greeting = format!("{} greets {host}", self.setup.host);
        self.helo = Some(host);
        let mut all = vec![greeting];
        if extended {
            all.push("PIPELINING".to_owned());
            all.push(format!("SIZE {LARGEST}"));
            all.extend(["8BITMIME", "ENHANCEDSTATUSCODES", "CHUNKING"].map(str::to_owned));
            if self.setup.can_secure && !self.stream.wire.is_secure() {
                all.push("STARTTLS".to_owned());
            }
            if self.setup.role == Role::Sending && self.stream.wire.is_secure() {
                all.push("AUTH PLAIN LOGIN".to_owned());
            }
        }
        self.stream.say(lines(250, &all));
    }

    async fn secure(&mut self) -> Result<Flow> {
        if self.stream.wire.is_secure() || !self.setup.can_secure {
            self.say(&Reply::order());
            return Ok(Flow::On);
        }
        if !self.stream.held().is_empty() {
            self.say(&Reply::new(
                554,
                "5.5.0 Data received before the encryption",
            ));
            return Ok(Flow::End);
        }
        let last = Reply::new(220, "2.0.0 Ready to start TLS").line();
        self.stream.secure(last.as_bytes()).await?;
        self.helo = None;
        self.mail = None;
        Ok(Flow::On)
    }
}
