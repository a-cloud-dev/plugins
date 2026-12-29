use std::num::NonZeroU32;
use std::time::Duration;

use acloud::prelude::*;
use io_imap::codec::fragmentizer::Fragmentizer;
use io_imap::coroutine::{ImapCoroutine, ImapCoroutineState, ImapYield};
use io_imap::rfc3501::fetch::{
    ImapMessageFetch, ImapMessageFetchError, ImapMessageFetchFirst, ImapMessageFetchOptions,
};
use io_imap::rfc3501::greeting::{ImapGreetingGet, ImapGreetingGetError, ImapGreetingGetOptions};
use io_imap::rfc3501::login::{ImapLogin, ImapLoginError, ImapLoginOptions};
use io_imap::rfc3501::select::{
    ImapMailboxSelect, ImapMailboxSelectError, ImapMailboxSelectOptions,
};
use io_imap::send::{ImapSendError, ImapStatusError};
use io_imap::types::fetch::{
    MacroOrMessageDataItemNames, MessageDataItem, MessageDataItemName as Name,
};
use io_imap::types::flag::FlagFetch;
use io_imap::types::mailbox::Mailbox;

use crate::smtp;
use crate::wire::{Next, Stream, Way};

pub const PIECE: u32 = 512 * 1024;
const LONGEST_ANSWER: u32 = PIECE + 64 * 1024;
const MOST_AT_ONCE: usize = 8 * 1024 * 1024;
const LONGEST_REASON: usize = 200;
const PATIENCE: Duration = Duration::from_secs(60);
const LONGEST: Duration = Duration::from_secs(300);

#[derive(Debug, PartialEq, Eq)]
pub enum Broken {
    Refused(String),
    TooMuch,
    Odd,
    Late,
    Gone,
}

impl From<ImapStatusError> for Broken {
    fn from(said: ImapStatusError) -> Self {
        let plain = said.text.chars().filter(|sign| !sign.is_control());
        Self::Refused(plain.take(LONGEST_REASON).collect())
    }
}

impl From<ImapSendError> for Broken {
    fn from(error: ImapSendError) -> Self {
        match error {
            ImapSendError::Eof => Self::Gone,
            ImapSendError::MessageTooLong(_) | ImapSendError::ResponseTooLong(_) => Self::TooMuch,
            _ => Self::Odd,
        }
    }
}

macro_rules! broken {
    ($($error:ident),*) => {$(
        impl From<$error> for Broken {
            fn from(error: $error) -> Self {
                match error {
                    $error::No(said) | $error::Bad(said) => said.into(),
                    $error::Bye(_) => Self::Gone,
                    $error::Send(error) => error.into(),
                    _ => Self::Odd,
                }
            }
        }
    )*};
}

broken!(
    ImapLoginError,
    ImapMailboxSelectError,
    ImapMessageFetchError
);

impl From<ImapGreetingGetError> for Broken {
    fn from(error: ImapGreetingGetError) -> Self {
        match error {
            ImapGreetingGetError::Bye(_) | ImapGreetingGetError::Eof => Self::Gone,
            ImapGreetingGetError::MessageTooLong(_) => Self::TooMuch,
            _ => Self::Odd,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Opened {
    pub validity: u32,
    pub next: Option<u32>,
    pub count: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Known {
    pub uid: NonZeroU32,
    pub size: u32,
    pub flags: Vec<String>,
}

impl Known {
    fn of(items: &[MessageDataItem<'_>]) -> Option<Self> {
        let (mut uid, mut size, mut flags) = (None, None, None);
        for item in items {
            match item {
                MessageDataItem::Uid(found) => uid = Some(*found),
                MessageDataItem::Rfc822Size(found) => size = Some(*found),
                MessageDataItem::Flags(found) => {
                    let named = found.iter().map(|flag| match flag {
                        FlagFetch::Flag(flag) => flag.to_string(),
                        FlagFetch::Recent => "\\Recent".to_owned(),
                    });
                    flags = Some(named.collect());
                }
                _ => {}
            }
        }
        Some(Self {
            uid: uid?,
            size: size?,
            flags: flags?,
        })
    }
}

pub struct Reader<W> {
    stream: Stream<W>,
    fragments: Fragmentizer,
    asked: u32,
    is_broken: bool,
    pub(super) within: Duration,
}

impl<W: Way> Reader<W> {
    pub async fn begin(way: W, name: &str, password: &str) -> Result<Self, Broken> {
        let mut reader = Self {
            stream: Stream::new(way),
            fragments: Fragmentizer::new(LONGEST_ANSWER),
            asked: 0,
            is_broken: false,
            within: LONGEST,
        };
        let greeting = ImapGreetingGet::new(ImapGreetingGetOptions::default());
        if reader.run(greeting).await?.pre_authenticated {
            return Err(Broken::Odd);
        }
        let login = ImapLogin::new(name, password, ImapLoginOptions::default());
        reader.run(login.map_err(|_| Broken::Odd)?).await?;
        Ok(reader)
    }

    pub async fn open(&mut self, folder: &str) -> Result<Opened, Broken> {
        let folder = Mailbox::try_from(folder.to_owned()).map_err(|_| Broken::Odd)?;
        let select = ImapMailboxSelect::new(folder, ImapMailboxSelectOptions::default());
        let found = self.run(select).await?.data;
        Ok(Opened {
            validity: found.uid_validity.ok_or(Broken::Odd)?.get(),
            next: found.uid_next.map(NonZeroU32::get),
            count: found.exists.ok_or(Broken::Odd)?,
        })
    }

    pub async fn list(
        &mut self,
        first: NonZeroU32,
        last: NonZeroU32,
    ) -> Result<Vec<Known>, Broken> {
        let range = format!("{first}:{last}");
        let range = range.as_str().try_into().map_err(|_| Broken::Odd)?;
        let wanted = vec![Name::Uid, Name::Flags, Name::Rfc822Size];
        let fetch = ImapMessageFetch::new(range, named(wanted), by_uid());
        let found = self.run(fetch).await?.data;
        let known = found.values().filter_map(|items| Known::of(items.as_ref()));
        let asked = known.filter(|one| (first..=last).contains(&one.uid));
        let mut known: Vec<Known> = asked.collect();
        known.sort_unstable_by_key(|one| one.uid);
        Ok(known)
    }

    pub async fn mail(
        &mut self,
        uid: NonZeroU32,
        mut keep: impl FnMut(&[u8]) -> acloud::Result<()>,
    ) -> Result<u32, Broken> {
        let mut taken = 0;
        loop {
            let piece = self.piece(uid, taken).await?;
            taken += u32::try_from(piece.len()).map_err(|_| Broken::TooMuch)?;
            if taken as usize > smtp::LARGEST {
                return Err(Broken::TooMuch);
            }
            keep(&piece).map_err(|_| Broken::Gone)?;
            if piece.len() < PIECE as usize {
                return Ok(taken);
            }
        }
    }

    async fn piece(&mut self, uid: NonZeroU32, start: u32) -> Result<Vec<u8>, Broken> {
        let most = NonZeroU32::new(PIECE).ok_or(Broken::Odd)?;
        let body = Name::BodyExt {
            section: None,
            partial: Some((start, most)),
            peek: true,
        };
        let fetch = ImapMessageFetchFirst::new(uid, named(vec![Name::Uid, body]), by_uid());
        let items = self.run(fetch).await?;
        let found = items.into_iter().find_map(|item| match item {
            MessageDataItem::BodyExt {
                section: None,
                origin: Some(origin),
                data,
            } if origin == start => Some(data.into_option()),
            _ => None,
        });
        let data = match found.ok_or(Broken::Odd)? {
            Some(data) => data,
            None if start > 0 => return Ok(Vec::new()),
            None => return Err(Broken::Odd),
        };
        match data.len() > PIECE as usize {
            true => Err(Broken::TooMuch),
            false => Ok(data.into_owned()),
        }
    }

    async fn run<T, E: Into<Broken>>(
        &mut self,
        job: impl ImapCoroutine<Yield = ImapYield, Return = Result<T, E>>,
    ) -> Result<T, Broken> {
        if self.is_broken {
            return Err(Broken::Gone);
        }
        let done = self.ask(job).await;
        self.is_broken = !matches!(done, Ok(_) | Err(Broken::Refused(_)));
        done
    }

    async fn ask<T, E: Into<Broken>>(
        &mut self,
        mut job: impl ImapCoroutine<Yield = ImapYield, Return = Result<T, E>>,
    ) -> Result<T, Broken> {
        let mut given: Option<Vec<u8>> = None;
        let mut heard = 0;
        self.stream.calm();
        let until = Timestamp::now().plus(self.within);
        loop {
            match job.resume(&mut self.fragments, given.take().as_deref()) {
                ImapCoroutineState::Yielded(ImapYield::WantsTag) => {
                    self.asked += 1;
                    given = Some(format!("m{}", self.asked).into_bytes());
                }
                ImapCoroutineState::Yielded(ImapYield::WantsWrite(data)) => self.stream.say(data),
                ImapCoroutineState::Yielded(ImapYield::WantsRead) => {
                    if heard > MOST_AT_ONCE || self.fragments.is_max_message_size_exceeded() {
                        return Err(Broken::TooMuch);
                    }
                    if Timestamp::now() > until {
                        return Err(Broken::Late);
                    }
                    let some = self.more().await?;
                    heard += some.len();
                    given = Some(some);
                }
                ImapCoroutineState::Complete(done) => return done.map_err(Into::into),
            }
        }
    }

    async fn more(&mut self) -> Result<Vec<u8>, Broken> {
        match self.stream.fill(PATIENCE).await {
            Ok(Next::Found(())) => {}
            Ok(Next::TooLong) => return Err(Broken::TooMuch),
            Ok(Next::Late) => return Err(Broken::Late),
            Ok(Next::Gone) | Err(_) => return Err(Broken::Gone),
        }
        let data = self.stream.held().to_vec();
        self.stream.used(data.len());
        Ok(data)
    }
}

fn by_uid() -> ImapMessageFetchOptions {
    ImapMessageFetchOptions {
        uid: true,
        ..ImapMessageFetchOptions::default()
    }
}

fn named(wanted: Vec<Name<'static>>) -> MacroOrMessageDataItemNames<'static> {
    MacroOrMessageDataItemNames::MessageDataItemNames(wanted)
}
