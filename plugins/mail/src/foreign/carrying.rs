use std::collections::BTreeSet;
use std::num::NonZeroU32;

use acloud::prelude::*;

use super::round::{Round, Stop};
use super::writer::Able;
use super::{Broken, Known};
use crate::gate::ports;
use crate::wishes::{Act, Done, Next, Order, Sign};

const TIME: i64 = 60;

#[derive(Default)]
pub struct Carried {
    pub is_new: bool,
    pub unseen: BTreeSet<String>,
}

struct Desk {
    able: Option<Able>,
    open: Option<(String, u32)>,
}

fn has(known: &Known, sign: Sign) -> bool {
    let word = match sign {
        Sign::Seen => "\\Seen",
        Sign::Flagged => "\\Flagged",
    };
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

    async fn done(&mut self, desk: &mut Desk, order: &Order) -> Result<Done, Broken> {
        if order.act == Act::Make {
            self.reader.create(&order.target).await?;
            return Ok(Done::Well);
        }
        let validity = match &desk.open {
            Some((far, validity)) if *far == order.far => *validity,
            _ => {
                desk.open = None;
                let validity = self.reader.select(&order.far).await?;
                desk.open = Some((order.far.clone(), validity));
                validity
            }
        };
        if validity != order.validity {
            return Ok(Done::Renewed);
        }
        let uid = NonZeroU32::new(order.uid).ok_or(Broken::Odd)?;
        let known = self.reader.list(uid, uid).await?;
        let Some(known) = known.first() else {
            return Ok(Done::Missing);
        };
        match order.act {
            Act::Mark(sign, is) if has(known, sign) != is => {
                self.reader.mark(uid, sign, is).await?;
            }
            Act::Mark(..) | Act::Check | Act::Make => {}
            Act::Erase => {
                let able = self.able(desk).await?;
                self.reader.erase(able, uid).await?;
            }
            Act::Move => {
                let able = self.able(desk).await?;
                let landed = self.reader.bring_to(able, uid, &order.target).await?;
                return Ok(Done::Moved(landed));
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
            let done = match self.done(&mut desk, &order).await {
                Err(Broken::Refused(_)) => Done::Refused,
                done => done?,
            };
            carried.is_new |= order.act == Act::Make && done == Done::Well;
            if done == Done::Moved(None) {
                carried.unseen.insert(order.target.clone());
            }
            ports::carried(id, round, order, done).await?;
        }
        Ok(carried)
    }

    pub(super) async fn resolve(&mut self) -> Result<(), Stop> {
        let mut after = 0;
        while let Some(last) = ports::resolve(self.task.id, self.task.round, after).await? {
            after = last;
        }
        Ok(())
    }
}
