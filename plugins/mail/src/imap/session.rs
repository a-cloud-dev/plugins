use std::time::Duration;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::serde::de::DeserializeOwned;
use acloud::service::{SignedIn, Step};

use super::command::Command;
use super::read::parse_command;
use super::reply::Reply;
use super::request::Request;
use super::uids::Uids;
use crate::store::programs::Shown;
use crate::wire::{Port, Stream};

const MOST_MISTAKES: u32 = 50;
const FIRST_WAIT: Duration = Duration::from_secs(60);
const WAIT: Duration = Duration::from_secs(30 * 60);

pub enum Stop {
    Refused(Reply),
    Bye(&'static str),
    Lost(Error),
    Gone,
    Secured,
}

impl From<Reply> for Stop {
    fn from(reply: Reply) -> Self {
        Self::Refused(reply)
    }
}

impl From<Error> for Stop {
    fn from(error: Error) -> Self {
        Self::Lost(error)
    }
}

pub type Handled<T = Reply> = Result<T, Stop>;

pub struct Selected {
    pub folder: Shown,
    pub uids: Uids,
    pub read_only: bool,
    pub seq: i64,
    pub told: Vec<i64>,
}

#[derive(Clone, Copy, Default)]
pub struct Enabled {
    pub condstore: bool,
    pub qresync: bool,
}

pub struct Session {
    pub(super) stream: Stream<Port>,
    pub(super) person: Option<SignedIn>,
    pub(super) selected: Option<Selected>,
    pub(super) enabled: Enabled,
    pub(super) tries: u32,
    mistakes: u32,
}

fn refusal(error: &Error) -> Reply {
    match error.kind() {
        ErrorKind::NotFound => Reply::no_code("NONEXISTENT", "there is no such thing"),
        ErrorKind::Conflict => Reply::no_code("ALREADYEXISTS", "there is already one"),
        ErrorKind::Invalid => Reply::no_code("CANNOT", "this is not possible"),
        ErrorKind::Denied => Reply::no_code("NOPERM", "this is not allowed"),
        ErrorKind::Limit => Reply::no_code("LIMIT", "this is too much at once"),
        _ => Reply::no_code("UNAVAILABLE", "try again later"),
    }
}

#[derive(PartialEq, Eq)]
enum Need {
    Nothing,
    Nobody,
    Person,
    Folder,
}

fn need(command: &Command) -> Need {
    match command {
        Command::Capability | Command::Noop | Command::Logout | Command::Id(_) => Need::Nothing,
        Command::StartTls | Command::Login { .. } | Command::Authenticate { .. } => Need::Nobody,
        Command::Close
        | Command::Unselect
        | Command::Check
        | Command::Expunge { .. }
        | Command::Search { .. }
        | Command::Fetch { .. }
        | Command::Store { .. }
        | Command::Copy { .. }
        | Command::Move { .. } => Need::Folder,
        _ => Need::Person,
    }
}

fn may_shrink(command: &Command) -> Option<bool> {
    match command {
        Command::Fetch { uid, .. } | Command::Store { uid, .. } | Command::Search { uid, .. } => {
            Some(*uid)
        }
        Command::Select { .. } | Command::Close | Command::Unselect | Command::Logout => None,
        _ => Some(true),
    }
}

impl Session {
    pub fn new(wire: Port) -> Self {
        Self {
            stream: Stream::new(wire),
            person: None,
            selected: None,
            enabled: Enabled::default(),
            tries: 0,
            mistakes: 0,
        }
    }

    pub(super) async fn ask<T: DeserializeOwned + 'static>(&self, step: Step<T>) -> Handled<T> {
        let Some(person) = &self.person else {
            return Err(Reply::bad("authenticate first").into());
        };
        step.by(person)
            .await
            .map_err(|error| refusal(&error).into())
    }

    pub(super) fn selected(&self) -> Handled<&Selected> {
        let found = self.selected.as_ref();
        found.ok_or_else(|| Reply::bad("no mailbox selected").into())
    }

    pub(super) fn writable(&self) -> Handled<&Selected> {
        let found = self.selected()?;
        match found.read_only {
            true => Err(Reply::no_code("READ-ONLY", "the mailbox is read-only").into()),
            false => Ok(found),
        }
    }

    pub(super) fn wait(&self) -> Duration {
        match self.person {
            Some(_) => WAIT,
            None => FIRST_WAIT,
        }
    }

    pub async fn run(mut self) -> Result<()> {
        let greeting = format!("* OK [CAPABILITY {}] ready\r\n", self.capabilities());
        self.stream.say(greeting);
        let stop = loop {
            if self.mistakes >= MOST_MISTAKES {
                break Stop::Bye("too many mistakes");
            }
            if let Err(stop) = self.turn().await {
                break stop;
            }
        };
        match stop {
            Stop::Bye(text) => self.stream.say(format!("* BYE {text}\r\n")),
            Stop::Lost(error) => return Err(error),
            Stop::Refused(_) | Stop::Gone | Stop::Secured => {}
        }
        self.stream.flush().await
    }

    async fn turn(&mut self) -> Handled<()> {
        let request = match self.request().await {
            Ok(request) => request,
            Err((tag, Stop::Refused(reply))) => {
                self.answer(tag.as_deref().unwrap_or("*"), &reply);
                return Ok(());
            }
            Err((_, stop)) => return Err(stop),
        };
        if self.person.is_some() {
            self.stream.calm();
        }
        let tag = request.tag.clone();
        match self.process(request).await {
            Ok(reply) | Err(Stop::Refused(reply)) => {
                self.answer(&tag, &reply);
                Ok(())
            }
            Err(Stop::Secured) => Ok(()),
            Err(stop) => Err(stop),
        }
    }

    pub(super) fn answer(&mut self, tag: &str, reply: &Reply) {
        self.mistakes += u32::from(reply.is_bad());
        let mut out = Vec::new();
        reply.write(&mut out, tag);
        self.stream.say(out);
    }

    async fn process(&mut self, request: Request) -> Handled {
        let command = parse_command(&request.tokens)?;
        let is_known = self.person.is_some();
        match need(&command) {
            Need::Nobody if is_known => return Ok(Reply::bad("already authenticated")),
            Need::Person | Need::Folder if !is_known => {
                return Ok(Reply::bad("authenticate first"));
            }
            Need::Folder => {
                self.selected()?;
            }
            _ => {}
        }
        let may_shrink = may_shrink(&command);
        let reply = match self.perform(&request, command).await {
            Ok(reply) | Err(Stop::Refused(reply)) => reply,
            Err(stop) => return Err(stop),
        };
        if let Some(may_shrink) = may_shrink {
            self.sync(may_shrink).await?;
        }
        Ok(reply)
    }

    async fn perform(&mut self, request: &Request, command: Command) -> Handled {
        match command {
            Command::Capability => Ok(self.capability()),
            Command::Noop | Command::Check => Ok(Reply::ok("completed")),
            Command::Logout => {
                self.stream.say("* BYE see you\r\n");
                self.answer(&request.tag, &Reply::ok("LOGOUT completed"));
                self.stream.flush().await?;
                Err(Stop::Gone)
            }
            Command::StartTls => self.start_tls(&request.tag).await,
            Command::Login { user, secret } => self.login(&user, &secret).await,
            Command::Authenticate { mechanism, initial } => {
                self.authenticate(&mechanism, initial).await
            }
            Command::Enable(names) => Ok(self.enable(&names)),
            Command::Id(_) => {
                self.stream.say("* ID (\"name\" \"a.cloud\")\r\n");
                Ok(Reply::ok("ID completed"))
            }
            Command::Namespace => {
                self.stream.say("* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n");
                Ok(Reply::ok("NAMESPACE completed"))
            }
            Command::Idle => self.idle().await,
            Command::Append {
                mailbox,
                flags,
                date,
            } => self.append(&mailbox, flags, date, &request.pile).await,
            other => self.perform_inside(&request.tag, other).await,
        }
    }

    async fn perform_inside(&mut self, tag: &str, command: Command) -> Handled {
        match command {
            Command::Close => self.close().await,
            Command::Unselect => {
                self.selected = None;
                Ok(Reply::ok("UNSELECT completed"))
            }
            Command::Expunge { uids } => self.expunge(uids.as_ref()).await,
            Command::Search { uid, returns, key } => self.search(tag, uid, returns, &key).await,
            Command::Fetch {
                uid,
                set,
                items,
                changed_since,
                vanished,
            } => {
                let since = changed_since.map(|seq| (seq, vanished));
                self.fetch(uid, &set, &items, since).await
            }
            Command::Store {
                uid,
                set,
                mode,
                silent,
                flags,
                unchanged_since,
            } => {
                let asked = (mode, flags.as_slice());
                self.store((uid, &set), asked, silent, unchanged_since)
                    .await
            }
            Command::Copy { uid, set, mailbox } => self.transfer((uid, &set), &mailbox, true).await,
            Command::Move { uid, set, mailbox } => {
                self.transfer((uid, &set), &mailbox, false).await
            }
            other => self.perform_on_boxes(other).await,
        }
    }
}
