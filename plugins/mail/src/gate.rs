use std::time::Duration;

use acloud::prelude::*;
use acloud::service::{News, SignedIn, within};

use crate::abroad::{Fate, Internet, Load, Source, carry};
use crate::connected::{Outcome, Task};
use crate::foreign;
use crate::hall::{Hall, Place};
use crate::proof::{self, Claim, Proof, Seen};
use crate::smtp::{Desk, Handed, Reach, Reply};

const AT_ONCE: u32 = 256 * 1024;
const FAREWELLS: &str = "farewells";
const OUTBOX: &str = "outbox";
const MAILBOXES: &str = "mailboxes";
const LONGEST_ERRAND: Duration = Duration::from_secs(50 * 60);
const LOOK_AGAIN: Duration = Duration::from_secs(60);

#[data]
pub struct Marked {
    pub seq: i64,
    pub refused: Vec<i64>,
}

struct Counter;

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

async fn deliver(news: &News) -> Result<()> {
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

pub fn call_the_couriers() -> Result<()> {
    ports::tell(OUTBOX, "new")
}

pub fn call_the_farewells() -> Result<()> {
    ports::tell(FAREWELLS, "new")
}

pub fn call_the_fetchers() -> Result<()> {
    ports::tell(MAILBOXES, "new")
}

async fn fetch(task: &Task) -> Result<()> {
    let outcome = match task.is_looking {
        true => foreign::find(&task.domain).await,
        false => match foreign::enter(task).await {
            Ok(_) => Outcome::SignedIn,
            Err(outcome) => outcome,
        },
    };
    ports::fetched(task.id, task.round, outcome).await
}

pub fn name_of(person: &str) -> String {
    format!("box-{person}")
}

pub fn tell(person: &str) -> Result<()> {
    ports::tell(name_of(person), "changed")
}

#[acloud::service]
pub mod ports {
    use acloud::log;
    use acloud::prelude::*;
    use acloud::service::{Connection, News};

    use super::{
        Counter, FAREWELLS, Hall, LOOK_AGAIN, MAILBOXES, Marked, OUTBOX, Place, deliver, fetch,
    };
    use crate::abroad::{Fate, Load};
    use crate::connected::{self, Outcome, Task};
    use crate::farewell::{self, Goodbye};
    use crate::imap;
    use crate::office::{self, Receiving, errands};
    use crate::smtp::{Handed, Reach, Role, Session, Setup};
    use crate::store::programs::{self, Line, Opened, Shown, Since, Totals};
    use crate::store::{self, Chosen, Hunt, Inside, Marks, Turn};
    use crate::wire::packed::text_of;
    use crate::wire::{Port, raw_of};

    #[step]
    pub fn host() -> Result<String> {
        store::host()
    }

    #[step]
    pub fn may_send_as(address: String) -> Result<bool> {
        office::may_send_as(&me()?.id, &address)
    }

    #[step]
    pub fn reach(address: String) -> Result<Reach> {
        office::reach(&address)
    }

    #[step]
    pub fn piece(text: String) -> Result<String> {
        let bytes = raw_of(&text).ok_or_else(|| Error::invalid("broken bytes"))?;
        Ok(store::keep_piece(&bytes)?.id)
    }

    #[step]
    pub fn receive(mail: Handed) -> Result<(u16, String)> {
        let host = store::host()?;
        let reply = office::receive(&Receiving { host, mail })?;
        Ok((reply.code, reply.text))
    }

    #[step]
    pub fn errand() -> Result<Option<Load>> {
        errands::next()
    }

    #[step]
    pub fn outgoing(errand: i64, start: u64, size: u32) -> Result<String> {
        Ok(text_of(&errands::piece(errand, start, size)?))
    }

    #[step]
    pub fn settle(errand: i64, fates: Vec<Fate>) -> Result<()> {
        errands::settle(errand, &fates)
    }

    #[step]
    pub fn submit(mail: Handed) -> Result<(u16, String)> {
        let me = me()?;
        store::give(&me.id, &me.name)?;
        let reply = office::submit(&me.id, &mail)?;
        Ok((reply.code, reply.text))
    }

    #[step]
    pub fn welcome() -> Result<()> {
        let me = me()?;
        store::give(&me.id, &me.name)?;
        store::Box::open(&me.id).map(|_| ())
    }

    #[step]
    pub fn folders() -> Result<Vec<Shown>> {
        let all = store::Box::open(&me()?.id)?;
        Ok(all.0.into_iter().map(Shown::from).collect())
    }

    #[step]
    pub fn create(name: String) -> Result<()> {
        store::create(&me()?.id, &name).map(|_| ())
    }

    #[step]
    pub fn rename(folder: i64, name: String) -> Result<()> {
        store::rename(&me()?.id, folder, &name)
    }

    #[step]
    pub fn delete(folder: i64) -> Result<()> {
        store::remove_folder(&me()?.id, folder)
    }

    #[step]
    pub fn open(folder: i64) -> Result<Opened> {
        programs::opened(&me()?.id, folder)
    }

    #[step]
    pub fn totals(folder: i64) -> Result<Totals> {
        programs::totals(&me()?.id, folder)
    }

    #[step]
    pub fn since(folder: i64, seq: i64, last: i64) -> Result<Since> {
        programs::since(&me()?.id, folder, seq, last)
    }

    #[step]
    pub fn changed(folder: i64, seq: i64, after: i64) -> Result<Vec<Line>> {
        programs::changed(&me()?.id, folder, seq, after)
    }

    #[step]
    pub fn lines(folder: i64, uids: Vec<i64>, ahead: Option<u32>) -> Result<Vec<Line>> {
        programs::lines(&me()?.id, folder, &uids, ahead)
    }

    #[step]
    pub fn part_of(letter: i64, start: u64, size: u32) -> Result<String> {
        programs::piece(&me()?.id, letter, start, size)
    }

    #[step]
    pub fn hunt(folder: i64, wanted: Hunt) -> Result<Vec<i64>> {
        store::hunt(&me()?.id, folder, &wanted)
    }

    #[step]
    pub fn look(folder: i64, uids: Vec<i64>, inside: Inside) -> Result<Vec<i64>> {
        store::look(&me()?.id, folder, &uids, &inside)
    }

    #[step]
    pub fn mark(folder: i64, uids: Vec<i64>, marks: Marks, since: Option<i64>) -> Result<Marked> {
        let turn = Turn::take(&me()?.id)?;
        let refused = match since {
            Some(since) => programs::newer(&turn.person, folder, &uids, since)?,
            None => Vec::new(),
        };
        let mut uids = uids;
        uids.retain(|uid| !refused.contains(uid));
        store::mark(&turn, &Chosen::Uids(folder, &uids), &marks)?;
        let seq = turn.seq;
        Ok(Marked { seq, refused })
    }

    #[step]
    pub fn expunge(folder: i64, uids: Option<Vec<i64>>) -> Result<()> {
        programs::expunge(&me()?.id, folder, uids)
    }

    #[step]
    pub fn transfer(from: i64, uids: Vec<i64>, to: i64, keep: bool) -> Result<Vec<(i64, i64)>> {
        let turn = Turn::take(&me()?.id)?;
        store::find(&turn.person, to)?;
        office::transfer(&turn, (from, &uids), to, keep)
    }

    #[step]
    pub fn append(
        folder: i64,
        marks: Marks,
        at: Option<i64>,
        pieces: Vec<String>,
        last: String,
    ) -> Result<i64> {
        let last = raw_of(&last).ok_or_else(|| Error::invalid("broken bytes"))?;
        office::append(&me()?.id, (folder, at), marks, (&pieces, &last))
    }

    #[worker(10)]
    async fn courier(mut news: News) -> Result<()> {
        news.listen(OUTBOX)?;
        while news.next(LOOK_AGAIN).await? {
            deliver(&news).await?;
        }
        Ok(())
    }

    #[step]
    pub fn goodbye() -> Result<Option<Goodbye>> {
        farewell::next()
    }

    #[step]
    pub fn parted(id: i64, reply: farewell::Reply) -> Result<()> {
        farewell::settle(id, reply)
    }

    #[worker]
    async fn farewells(mut news: News) -> Result<()> {
        news.listen(FAREWELLS)?;
        while news.next(LOOK_AGAIN).await? {
            while let Some(one) = goodbye().await? {
                parted(one.id, farewell::call(&farewell::Internet, &one.link).await).await?;
            }
        }
        Ok(())
    }

    #[step]
    pub fn mailbox() -> Result<Option<Task>> {
        connected::claim()
    }

    #[step]
    pub fn fetched(id: i64, round: i64, outcome: Outcome) -> Result<()> {
        connected::settle(id, round, &outcome)
    }

    #[worker(8)]
    async fn fetchers(mut news: News) -> Result<()> {
        news.listen(MAILBOXES)?;
        while news.next(LOOK_AGAIN).await? {
            while !news.is_ending() {
                let Some(task) = mailbox().await? else {
                    break;
                };
                if let Err(error) = fetch(&task).await {
                    log::info!("a connected mailbox was left early: {error}");
                }
            }
        }
        Ok(())
    }

    async fn talk(mut client: Connection, role: Role, is_secure: bool) -> Result<()> {
        let Some(_place) = Place::take(Hall::Mails) else {
            return client.send("421 4.3.2 Too busy, try again later\r\n").await;
        };
        let setup = Setup {
            host: host().await?,
            role,
            can_secure: true,
        };
        let session = Session::new(Port::new(client, is_secure), Counter, setup);
        session.run().await
    }

    #[port(25, secure_later)]
    async fn smtp(client: Connection) -> Result<()> {
        talk(client, Role::Receiving, false).await
    }

    #[port(587, secure_later)]
    async fn submission(client: Connection) -> Result<()> {
        talk(client, Role::Sending, false).await
    }

    #[port(465, secure)]
    async fn submissions(client: Connection) -> Result<()> {
        talk(client, Role::Sending, true).await
    }

    async fn read(mut client: Connection, is_secure: bool) -> Result<()> {
        let Some(_place) = Place::take(Hall::Programs) else {
            return client.send("* BYE too many connections\r\n").await;
        };
        imap::Session::new(Port::new(client, is_secure)).run().await
    }

    #[port(143, secure_later)]
    async fn imap(client: Connection) -> Result<()> {
        read(client, false).await
    }

    #[port(993, secure)]
    async fn imaps(client: Connection) -> Result<()> {
        read(client, true).await
    }
}
