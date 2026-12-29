use std::num::NonZeroU32;
use std::time::Duration;

use acloud::prelude::*;
use io_imap::codec::fragmentizer::Fragmentizer;
use io_imap::coroutine::{ImapCoroutine, ImapCoroutineState, ImapYield};
use io_imap::rfc3501::append::ImapMessageAppendOptions;
use io_imap::rfc3501::append_stream::{ImapMessageAppendStream, ImapMessageAppendStreamYield};
use io_imap::rfc3501::examine::{ImapMailboxExamine, ImapMailboxExamineOptions};
use io_imap::rfc3501::fetch::{ImapMessageFetch, ImapMessageFetchFirst, ImapMessageFetchOptions};
use io_imap::rfc3501::list::ImapMailboxList;
use io_imap::rfc3501::search::{ImapMessageSearch, ImapMessageSearchOptions};
use io_imap::types::core::Vec1;
use io_imap::types::fetch::{
    MacroOrMessageDataItemNames, MessageDataItem, MessageDataItemName as Name,
};
use io_imap::types::flag::{Flag, FlagFetch};
use io_imap::types::mailbox::{ListMailbox, Mailbox};
use io_imap::types::search::SearchKey;

use super::Broken;
use super::folders::{FarPlace, sorted};
use crate::gate::ports;
use crate::smtp;
use crate::wire::{Next, Stream, Way};

pub const PIECE: u32 = 512 * 1024;
const LONGEST_ANSWER: u32 = PIECE + 64 * 1024;
const MOST_AT_ONCE: usize = 8 * 1024 * 1024;
const PATIENCE: Duration = Duration::from_secs(60);
const LONGEST: Duration = Duration::from_secs(120);
const SLOWEST: u32 = 50 * 1024;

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
    pub at: Timestamp,
}

impl Known {
    fn of(items: &[MessageDataItem<'_>]) -> Option<Self> {
        let (mut uid, mut size, mut flags, mut at) = (None, None, None, None);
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
                MessageDataItem::InternalDate(found) => {
                    at = Some(past(found.as_ref().timestamp()));
                }
                _ => {}
            }
        }
        Some(Self {
            uid: uid?,
            size: size?,
            flags: flags?,
            at: at?,
        })
    }
}

struct Heard {
    bytes: usize,
    until: Timestamp,
}

pub struct Reader<W> {
    stream: Stream<W>,
    fragments: Fragmentizer,
    asked: u32,
    is_broken: bool,
    pub(super) within: Duration,
    pub(super) over: Option<Timestamp>,
    pub(super) round: Option<(i64, i64)>,
}

fn time_for(size: u32) -> Duration {
    LONGEST + Duration::from_secs((size / SLOWEST).into())
}

impl<W: Way> Reader<W> {
    pub fn enter(way: W) -> Self {
        Self {
            stream: Stream::new(way),
            fragments: Fragmentizer::new(LONGEST_ANSWER),
            asked: 0,
            is_broken: false,
            within: LONGEST,
            over: None,
            round: None,
        }
    }

    pub async fn folders(&mut self) -> Result<Vec<FarPlace>, Broken> {
        let root = Mailbox::try_from(String::new()).map_err(|_| Broken::Odd)?;
        let every = ListMailbox::try_from("*").map_err(|_| Broken::Odd)?;
        let found = self.run(ImapMailboxList::new(root, every)).await?.data;
        Ok(sorted(&found))
    }

    pub async fn open(&mut self, folder: &str) -> Result<Opened, Broken> {
        let folder = Mailbox::try_from(folder.to_owned()).map_err(|_| Broken::Odd)?;
        let examine = ImapMailboxExamine::new(folder, ImapMailboxExamineOptions::default());
        let found = self.run(examine).await?.data;
        Ok(Opened {
            validity: found.uid_validity.ok_or(Broken::Odd)?.get(),
            next: found.uid_next.map(NonZeroU32::get),
            count: found.exists.ok_or(Broken::Odd)?,
        })
    }

    pub async fn uids(&mut self) -> Result<Vec<NonZeroU32>, Broken> {
        let by_uid = ImapMessageSearchOptions { uid: true };
        let search = ImapMessageSearch::new(Vec1::from(SearchKey::All), by_uid);
        let mut found = self.run(search).await?.data;
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }

    pub async fn list(
        &mut self,
        first: NonZeroU32,
        last: NonZeroU32,
    ) -> Result<Vec<Known>, Broken> {
        let range = format!("{first}:{last}");
        let range = range.as_str().try_into().map_err(|_| Broken::Odd)?;
        let wanted = vec![Name::Uid, Name::Flags, Name::Rfc822Size, Name::InternalDate];
        let fetch = ImapMessageFetch::new(range, named(wanted), by_uid());
        let found = self.run(fetch).await?.data;
        let known = found.values().filter_map(|items| Known::of(items.as_ref()));
        let asked = known.filter(|one| (first..=last).contains(&one.uid));
        let mut known: Vec<Known> = asked.collect();
        known.sort_unstable_by_key(|one| one.uid);
        Ok(known)
    }

    pub async fn whole_mail(
        &mut self,
        known: &Known,
        keep: impl AsyncFnMut(Vec<u8>) -> acloud::Result<()>,
    ) -> Result<u32, Broken> {
        let before = self.over;
        self.over = before.map(|_| Timestamp::now().plus(time_for(known.size)));
        let read = self.mail(known.uid, keep).await;
        self.over = before;
        read.map_err(|broken| match broken {
            Broken::Over => Broken::Late,
            broken => broken,
        })
    }

    pub async fn mail(
        &mut self,
        uid: NonZeroU32,
        mut keep: impl AsyncFnMut(Vec<u8>) -> acloud::Result<()>,
    ) -> Result<u32, Broken> {
        let mut taken = 0;
        loop {
            let piece = self.piece(uid, taken).await?;
            let is_last = piece.len() < PIECE as usize;
            taken += u32::try_from(piece.len()).map_err(|_| Broken::TooMuch)?;
            if taken as usize > smtp::LARGEST {
                return Err(Broken::TooMuch);
            }
            keep(piece).await.map_err(|_| Broken::Gone)?;
            if is_last {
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

    async fn may_ask(&self) -> Result<(), Broken> {
        if self.is_broken {
            return Err(Broken::Gone);
        }
        if self.over.is_some_and(|over| Timestamp::now() > over) {
            return Err(Broken::Over);
        }
        match self.round {
            Some((id, round)) if !matches!(ports::goes_on(id, round).await, Ok(true)) => {
                Err(Broken::Gone)
            }
            _ => Ok(()),
        }
    }

    pub(super) async fn run<T, E: Into<Broken>>(
        &mut self,
        job: impl ImapCoroutine<Yield = ImapYield, Return = Result<T, E>>,
    ) -> Result<T, Broken> {
        self.may_ask().await?;
        self.is_broken = true;
        let done = W::in_time(self.within, self.ask(job)).await;
        let done = done.unwrap_or(Err(Broken::Late));
        self.is_broken = !matches!(done, Ok(_) | Err(Broken::Refused(_)));
        done
    }

    async fn ask<T, E: Into<Broken>>(
        &mut self,
        mut job: impl ImapCoroutine<Yield = ImapYield, Return = Result<T, E>>,
    ) -> Result<T, Broken> {
        let mut given: Option<Vec<u8>> = None;
        let mut heard = self.begin();
        loop {
            match job.resume(&mut self.fragments, given.take().as_deref()) {
                ImapCoroutineState::Yielded(wish) => given = self.fulfil(wish, &mut heard).await?,
                ImapCoroutineState::Complete(done) => return done.map_err(Into::into),
            }
        }
    }

    pub async fn append(
        &mut self,
        folder: &str,
        size: u32,
        piece: impl AsyncFnMut(u64) -> acloud::Result<Vec<u8>>,
    ) -> Result<(), Broken> {
        self.may_ask().await?;
        self.is_broken = true;
        let done = W::in_time(time_for(size), self.lay_down(folder, size, piece)).await;
        let done = done.unwrap_or(Err(Broken::Late));
        self.is_broken = !matches!(done, Ok(()) | Err(Broken::Refused(_)));
        done
    }

    async fn lay_down(
        &mut self,
        folder: &str,
        size: u32,
        mut piece: impl AsyncFnMut(u64) -> acloud::Result<Vec<u8>>,
    ) -> Result<(), Broken> {
        let folder = Mailbox::try_from(folder.to_owned()).map_err(|_| Broken::Odd)?;
        let seen = ImapMessageAppendOptions {
            flags: vec![Flag::Seen],
            ..ImapMessageAppendOptions::default()
        };
        let mut job = ImapMessageAppendStream::new(folder, size, seen);
        let mut given: Option<Vec<u8>> = None;
        let mut heard = self.begin();
        loop {
            let wish = match job.resume(&mut self.fragments, given.take().as_deref()) {
                ImapCoroutineState::Complete(done) => {
                    return done.map(|_| ()).map_err(Broken::from);
                }
                ImapCoroutineState::Yielded(wish) => wish,
            };
            given = match wish {
                ImapMessageAppendStreamYield::WantsStream => {
                    self.pour(size.into(), &mut piece).await?;
                    heard = self.begin();
                    None
                }
                ImapMessageAppendStreamYield::WantsTag => {
                    self.fulfil(ImapYield::WantsTag, &mut heard).await?
                }
                ImapMessageAppendStreamYield::WantsRead => {
                    self.fulfil(ImapYield::WantsRead, &mut heard).await?
                }
                ImapMessageAppendStreamYield::WantsWrite(data) => {
                    self.fulfil(ImapYield::WantsWrite(data), &mut heard).await?
                }
            };
        }
    }

    async fn pour(
        &mut self,
        size: u64,
        piece: &mut impl AsyncFnMut(u64) -> acloud::Result<Vec<u8>>,
    ) -> Result<(), Broken> {
        let mut place = 0;
        while place < size {
            let some = piece(place).await.map_err(|_| Broken::Gone)?;
            place += some.len() as u64;
            if some.is_empty() || place > size {
                return Err(Broken::Gone);
            }
            self.stream.say(some);
            self.flush().await?;
        }
        Ok(())
    }

    fn begin(&mut self) -> Heard {
        self.stream.calm();
        Heard {
            bytes: 0,
            until: Timestamp::now().plus(self.within),
        }
    }

    async fn fulfil(
        &mut self,
        wish: ImapYield,
        heard: &mut Heard,
    ) -> Result<Option<Vec<u8>>, Broken> {
        match wish {
            ImapYield::WantsTag => {
                self.asked += 1;
                Ok(Some(format!("m{}", self.asked).into_bytes()))
            }
            ImapYield::WantsWrite(data) => {
                self.stream.say(data);
                Ok(None)
            }
            ImapYield::WantsRead => {
                if heard.bytes > MOST_AT_ONCE || self.fragments.is_max_message_size_exceeded() {
                    return Err(Broken::TooMuch);
                }
                if Timestamp::now() > heard.until {
                    return Err(Broken::Late);
                }
                let some = self.more().await?;
                heard.bytes += some.len();
                Ok(Some(some))
            }
        }
    }

    async fn flush(&mut self) -> Result<(), Broken> {
        let sent = W::in_time(LONGEST, self.stream.flush()).await;
        sent.ok_or(Broken::Late)?.map_err(|_| Broken::Gone)
    }

    async fn more(&mut self) -> Result<Vec<u8>, Broken> {
        self.flush().await?;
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

fn past(seconds: i64) -> Timestamp {
    let now = Timestamp::now().unix_seconds();
    Timestamp::from_unix_seconds(seconds.clamp(0, now))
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
