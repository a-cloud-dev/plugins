use std::collections::HashSet;
use std::num::NonZeroU32;

use acloud::prelude::*;
use acloud::service::Connection;
use sha2::{Digest, Sha256};

use super::{Broken, Known, Opened, Reader};
use crate::connected::{At, Brought, Counted, Laid, Outcome, Signs, Task, Window};
use crate::gate::ports;
use crate::smtp;
use crate::store::SENT;
use crate::wire::packed::text_of;
use crate::wire::{Port, raw_of};

const TIME: i64 = 120;
const LONGEST: i64 = 8 * 60;
const FIRST: usize = 200;
const LATER: usize = 2000;
const LISTED: usize = 50;
const WIDEST: u32 = 500;
const TOGETHER: usize = 10;
const MOST_BYTES: usize = 400 * 1024;
const COMPARED: usize = 20_000;
const MOST_MAILS: usize = 200_000;

pub enum Stop {
    There(Broken),
    Here(Error),
    Time,
}

impl From<Broken> for Stop {
    fn from(broken: Broken) -> Self {
        match broken {
            Broken::Over => Self::Time,
            broken => Self::There(broken),
        }
    }
}

impl From<Error> for Stop {
    fn from(error: Error) -> Self {
        Self::Here(error)
    }
}

pub struct Round<'a, F> {
    pub(super) task: &'a Task,
    pub(super) reader: Reader<Port>,
    until: i64,
    is_ending: F,
}

fn signs(known: &Known) -> Signs {
    let has = |name: &str| {
        known
            .flags
            .iter()
            .any(|flag| flag.eq_ignore_ascii_case(name))
    };
    Signs {
        seen: has("\\Seen"),
        flagged: has("\\Flagged"),
        answered: has("\\Answered"),
    }
}

fn windows(uids: &[u32], count: u32) -> Vec<Window> {
    let is_sure = uids.len() >= count as usize;
    let cut = uids.len().saturating_sub(MOST_MAILS);
    let kept = &uids[cut..];
    let mut first = if cut == 0 { 1 } else { kept[0] };
    let mut windows = Vec::new();
    for some in kept.chunks(COMPARED) {
        let last = some.last().copied().unwrap_or(first);
        windows.push(Window {
            first,
            last,
            uids: some.to_vec(),
            is_sure,
        });
        first = last.saturating_add(1);
    }
    windows.push(Window {
        first,
        last: u32::MAX,
        uids: Vec::new(),
        is_sure,
    });
    windows
}

fn together(missing: &[u32]) -> usize {
    let newest = missing.first().copied().unwrap_or_default();
    let near = missing.iter().take(LISTED);
    near.take_while(|uid| newest - **uid < WIDEST).count()
}

impl<F: Fn() -> bool> Round<'_, F> {
    pub(super) fn check(&self) -> Result<(), Stop> {
        match Timestamp::now().unix_seconds() > self.until || (self.is_ending)() {
            true => Err(Stop::Time),
            false => Ok(()),
        }
    }

    async fn missing(&mut self, at: &At, count: u32) -> Result<Vec<u32>, Stop> {
        let uids: Vec<u32> = self
            .reader
            .uids()
            .await?
            .iter()
            .map(|uid| uid.get())
            .collect();
        let mut missing = Vec::new();
        for window in windows(&uids, count).into_iter().rev() {
            missing.extend(ports::compare(at.clone(), window).await?);
        }
        let numbers = missing
            .into_iter()
            .filter_map(|uid| u32::try_from(uid).ok());
        Ok(numbers.collect())
    }

    async fn read(&mut self, known: &Known) -> Result<Brought, Stop> {
        let mut print = Sha256::new();
        let mut last = Vec::new();
        let mut pieces = Vec::new();
        let read = self.reader.whole_mail(known, async |some| {
            print.update(&some);
            let before = std::mem::replace(&mut last, some);
            if !before.is_empty() {
                pieces.push(ports::piece(text_of(&before)).await?);
            }
            Ok(())
        });
        read.await?;
        let print = print.finalize();
        Ok(Brought {
            uid: known.uid.get(),
            print: print.iter().map(|byte| format!("{byte:02x}")).collect(),
            signs: signs(known),
            at: known.at.unix_seconds(),
            pieces,
            last: text_of(&last),
        })
    }

    async fn bring(&mut self, at: &At, known: Vec<Known>) -> Result<(), Stop> {
        let mut held: Vec<Brought> = Vec::new();
        let mut bytes = 0;
        for one in known.iter().rev() {
            if let Err(stop) = self.check() {
                if !held.is_empty() {
                    ports::bring(at.clone(), held).await?;
                }
                return Err(stop);
            }
            let size = one.size as usize;
            if size > smtp::LARGEST {
                ports::skip(at.clone(), vec![one.uid.get()]).await?;
                continue;
            }
            if held.len() == TOGETHER || bytes + size > MOST_BYTES && !held.is_empty() {
                ports::bring(at.clone(), std::mem::take(&mut held)).await?;
                bytes = 0;
            }
            match self.read(one).await {
                Ok(brought) => {
                    bytes += brought.last.len();
                    held.push(brought);
                }
                Err(stop) => {
                    if !held.is_empty() {
                        ports::bring(at.clone(), std::mem::take(&mut held)).await?;
                        bytes = 0;
                    }
                    let Stop::There(broken) = stop else {
                        return Err(stop);
                    };
                    ports::stumble(at.clone(), one.uid.get()).await?;
                    if !matches!(broken, Broken::Refused(_)) {
                        return Err(Stop::There(broken));
                    }
                }
            }
        }
        match held.is_empty() {
            true => Ok(()),
            false => Ok(ports::bring(at.clone(), held).await?),
        }
    }

    async fn copy(&mut self, at: &At, mut missing: &[u32]) -> Result<(), Stop> {
        while !missing.is_empty() {
            self.check()?;
            let (some, rest) = missing.split_at(together(missing).max(1));
            missing = rest;
            let ends =
                [some.last(), some.first()].map(|end| end.copied().and_then(NonZeroU32::new));
            let [Some(first), Some(last)] = ends else {
                continue;
            };
            let wanted: HashSet<u32> = some.iter().copied().collect();
            let mut known = self.reader.list(first, last).await?;
            known.retain(|one| wanted.contains(&one.uid.get()));
            let listed: HashSet<u32> = known.iter().map(|one| one.uid.get()).collect();
            let lost: Vec<u32> = wanted.difference(&listed).copied().collect();
            if !lost.is_empty() {
                ports::skip(at.clone(), lost).await?;
            }
            self.bring(at, known).await?;
        }
        Ok(())
    }

    async fn flags(&mut self, at: &At) -> Result<(), Stop> {
        for (first, last) in ports::windows(at.clone()).await? {
            let ends = [first, last].map(|end| u32::try_from(end).ok().and_then(NonZeroU32::new));
            let [Some(first), Some(last)] = ends else {
                continue;
            };
            let known = self.reader.list(first, last).await?;
            let found = known.iter().map(|one| (one.uid.get(), signs(one)));
            ports::flags(at.clone(), found.collect()).await?;
        }
        Ok(())
    }

    async fn look(&mut self, laid: &Laid, most: usize) -> Result<bool, Stop> {
        self.check()?;
        let opened = match self.reader.open(&laid.far).await {
            Err(Broken::Refused(_)) => return Ok(true),
            opened => opened?,
        };
        let Opened {
            validity,
            next,
            count,
        } = opened;
        let counted = Counted {
            validity,
            next,
            count,
        };
        let mut at = At {
            id: self.task.id,
            round: self.task.round,
            folder: 0,
        };
        let looked = ports::look_at(at.clone(), laid.clone(), counted).await?;
        at.folder = looked.folder;
        if !looked.is_same {
            let missing = self.missing(&at, count).await?;
            let some = &missing[..missing.len().min(most)];
            self.copy(&at, some).await?;
            if missing.len() > most {
                return Ok(false);
            }
            ports::whole(at.clone(), counted).await?;
        }
        self.flags(&at).await?;
        Ok(true)
    }

    async fn file(&mut self, sent: &Laid, due: Vec<i64>) -> Result<(), Stop> {
        let (id, round) = (self.task.id, self.task.round);
        for posting in due {
            self.check()?;
            let Some(size) = ports::file(id, round, posting).await? else {
                continue;
            };
            let size = u32::try_from(size).map_err(|_| Broken::TooMuch)?;
            let piece = async |start| {
                let text = ports::copy_of(id, round, posting, start).await?;
                raw_of(&text).ok_or_else(|| Error::invalid("broken bytes"))
            };
            match self.reader.append(&sent.far, size, piece).await {
                Err(Broken::Refused(_)) => {}
                done => {
                    done?;
                    ports::filed(id, round, posting).await?;
                    self.look(sent, LATER).await?;
                }
            }
        }
        Ok(())
    }

    async fn laid(&mut self) -> Result<Vec<Laid>, Stop> {
        let folders = self.reader.folders().await?;
        Ok(ports::lay(self.task.id, self.task.round, folders).await?)
    }

    async fn look_at_all(&mut self, laid: &[Laid]) -> Result<(), Stop> {
        let met = laid.iter().position(|one| one.kind == SENT).unwrap_or(0);
        let mut most = FIRST;
        loop {
            let mut is_whole = true;
            for (place, one) in laid.iter().enumerate() {
                is_whole &= self.look(one, most).await?;
                if place == met {
                    while ports::acquaint(self.task.id, self.task.round).await? {}
                }
            }
            if is_whole {
                return Ok(());
            }
            most = LATER;
        }
    }

    async fn run(&mut self) -> Result<Outcome, Stop> {
        let (id, round) = (self.task.id, self.task.round);
        let mut laid = self.laid().await?;
        let carried = self.carry().await?;
        if carried.is_new {
            laid = self.laid().await?;
        }
        if self.task.is_brief {
            for one in laid.iter().filter(|one| carried.unseen.contains(&one.far)) {
                self.look(one, LATER).await?;
            }
            self.resolve(false).await?;
            return Ok(Outcome::Carried);
        }
        let due = ports::unfiled(id, round).await?;
        self.look_at_all(&laid).await?;
        if let Some(sent) = laid.iter().find(|one| one.kind == SENT) {
            self.file(sent, due).await?;
        }
        self.resolve(true).await?;
        while ports::tidy(id, round).await? {}
        Ok(Outcome::Fetched(true))
    }
}

pub async fn copy(task: &Task, line: Connection, is_ending: impl Fn() -> bool) -> Result<Outcome> {
    let now = Timestamp::now().unix_seconds();
    let mut reader = Reader::enter(Port::new(line, true));
    reader.over = Some(Timestamp::from_unix_seconds(now + LONGEST));
    reader.round = Some((task.id, task.round));
    let mut round = Round {
        task,
        reader,
        until: now + TIME,
        is_ending,
    };
    match round.run().await {
        Ok(outcome) => Ok(outcome),
        Err(Stop::Time) => Ok(Outcome::Fetched(false)),
        Err(Stop::There(_)) => Ok(Outcome::Unreachable),
        Err(Stop::Here(error)) => Err(error),
    }
}
