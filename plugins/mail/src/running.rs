use std::time::Duration;

use acloud::prelude::*;
use acloud::service::{News, SignedIn, within};

use crate::abroad::{Fate, Internet, Load, Source, carry};
use crate::connected::{Outcome, Task};
use crate::foreign;
use crate::gate::ports;
use crate::proof::{self, Claim, Proof, Seen};
use crate::smtp::{Desk, Handed, Reach, Reply};

const AT_ONCE: u32 = 256 * 1024;
const LONGEST_ERRAND: Duration = Duration::from_secs(50 * 60);

pub struct Counter;

impl Desk<SignedIn> for Counter {
    async fn may_send_as(&self, person: &SignedIn, address: &str) -> Result<bool> {
        ports::may_send_as(address.to_owned()).by(person).await
    }

    async fn reach(&self, address: &str) -> Result<Reach> {
        ports::reach(address.to_owned()).await
    }

    async fn piece(&self, bytes: Vec<u8>) -> Result<String> {
        ports::piece(crate::wire::packed::text_of(&bytes)).await
    }

    async fn prove(&self, claim: &Claim<'_>, seen: &Seen) -> Proof {
        proof::prove(&proof::Internet, claim, seen).await
    }

    async fn take(&self, by: Option<&SignedIn>, mail: Handed) -> Result<Reply> {
        let (code, text) = match by {
            Some(person) => ports::submit(mail).by(person).await?,
            None => ports::receive(mail).await?,
        };
        Ok(Reply::new(code, &text))
    }
}

struct Stored<'a>(&'a News);

impl Source for Stored<'_> {
    async fn piece(&self, load: &Load, start: u64) -> Result<Vec<u8>> {
        let text = ports::outgoing(load.errand, start, AT_ONCE).await?;
        crate::wire::raw_of(&text).ok_or_else(|| Error::invalid("broken bytes"))
    }

    fn may_finish(&self) -> bool {
        !self.0.is_ending()
    }
}

pub async fn deliver(news: &News) -> Result<()> {
    while !news.is_ending() {
        let Some(load) = ports::errand().await? else {
            break;
        };
        let name = ports::host().await?;
        let work = async { Ok(carry(&Internet, &Stored(news), &name, &load).await) };
        let fates = within(LONGEST_ERRAND, work).await.unwrap_or_else(|_| {
            let late = Fate::Later("the other server took too long".to_owned());
            vec![late; load.to.len()]
        });
        ports::settle(load.errand, fates).await?;
    }
    Ok(())
}

pub async fn fetch(task: &Task, news: &News) -> Result<()> {
    let outcome = match task.is_looking {
        true => foreign::find(&task.domain).await,
        false => match foreign::enter(task).await {
            Ok(line) => {
                ports::fetched(task.id, task.round, Outcome::SignedIn).await?;
                foreign::copy(task, line, || news.is_ending()).await?
            }
            Err(outcome) => outcome,
        },
    };
    ports::fetched(task.id, task.round, outcome).await
}
