use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::time::Duration;

use acloud::prelude::*;
use acloud::service::within;

use super::round::{Round, Stop};
use super::writer::Able;
use super::{Broken, Known};
use crate::gate::ports;
use crate::wishes::{Act, Done, Next, Order, Sign, Spot};

const TIME: i64 = 60;
const DELETED: &str = "\\Deleted";
const LONGEST_ORDER: Duration = Duration::from_secs(120);

#[derive(Default)]
pub struct Carried {
    pub is_new: bool,
    pub unseen: BTreeSet<String>,
}

struct Desk {
    able: Option<Able>,
    open: Option<(String, u32)>,
}

fn word(sign: Sign) -> &'static str {
    match sign {
        Sign::Seen => "\\Seen",
        Sign::Flagged => "\\Flagged",
    }
}

fn has(known: &Known, word: &str) -> bool {
    known
        .flags
        .iter()
        .any(|flag| flag.eq_ignore_ascii_case(word))
}

impl<F: Fn() -> bool> Round<'_, F> {
    async fn able(&mut self, desk: &mut Desk) -> Result<Able, Broken> {
        if let Some(able) = desk.able {
            return Ok(able);
        }
        let able = self.reader.able().await?;
        desk.able = Some(able);
        Ok(able)
    }

    async fn sees(&mut self, desk: &mut Desk, at: &Spot) -> Result<Result<Known, Done>, Broken> {
        let validity = match &desk.open {
            Some((far, validity)) if *far == at.far => *validity,
            _ => {
                desk.open = None;
                let validity = self.reader.select(&at.far).await?;
                desk.open = Some((at.far.clone(), validity));
                validity
            }
        };
        if validity != at.validity {
            return Ok(Err(Done::Renewed));
        }
        let uid = NonZeroU32::new(at.uid).ok_or(Broken::Odd)?;
        let known = self.reader.list(uid, uid).await?;
        Ok(known.into_iter().next().ok_or(Done::Missing))
    }

    async fn done(&mut self, desk: &mut Desk, order: &Order) -> Result<Done, Broken> {
        if order.act == Act::Make {
            self.reader.create(&order.target).await?;
            return Ok(Done::Well);
        }
        if let Some(twin) = &order.twin {
            let Ok(known) = self.sees(desk, twin).await? else {
                return Ok(Done::Refused);
            };
            if has(&known, DELETED) {
                self.reader.spare(known.uid).await?;
            }
        }
        let known = match self.sees(desk, &order.at).await? {
            Ok(known) => known,
            Err(done) => return Ok(done),
        };
        let uid = NonZeroU32::new(order.at.uid).ok_or(Broken::Odd)?;
        match order.act {
            Act::Mark(sign, is) if has(&known, word(sign)) != is => {
                self.reader.mark(uid, sign, is).await?;
            }
            Act::Check if has(&known, DELETED) => self.reader.spare(uid).await?,
            Act::Mark(..) | Act::Check | Act::Make => {}
            Act::Erase => {
                let able = self.able(desk).await?;
                self.reader.erase(able, uid).await?;
            }
            Act::Move => {
                let able = self.able(desk).await?;
                return self.reader.bring_to(able, uid, &order.target).await;
            }
        }
        Ok(Done::Well)
    }

    pub(super) async fn carry(&mut self) -> Result<Carried, Stop> {
        let (id, round) = (self.task.id, self.task.round);
        let until = Timestamp::now().unix_seconds() + TIME;
        let mut carried = Carried::default();
        let mut desk = Desk {
            able: None,
            open: None,
        };
        while Timestamp::now().unix_seconds() < until {
            self.check()?;
            let order = match ports::wish(id, round).await? {
                Next::Order(order) => order,
                Next::More => continue,
                Next::Nothing => break,
            };
            let work = async { Ok(self.done(&mut desk, &order).await) };
            let done = match within(LONGEST_ORDER, work)
                .await
                .unwrap_or(Err(Broken::Late))
            {
                Ok(done) => done,
                Err(Broken::Refused(_)) => Done::Refused,
                Err(broken) => {
                    ports::carried(id, round, order, Done::Broken).await?;
                    return Err(broken.into());
                }
            };
            carried.is_new |= order.act == Act::Make && done == Done::Well;
            let target = order.target.clone();
            if !ports::carried(id, round, order, done).await? {
                carried.unseen.insert(target);
            }
        }
        Ok(carried)
    }

    pub(super) async fn resolve(&mut self, is_full: bool) -> Result<(), Stop> {
        let mut after = 0;
        let (id, round) = (self.task.id, self.task.round);
        while let Some(last) = ports::resolve(id, round, after, is_full).await? {
            after = last;
        }
        Ok(())
    }
}
