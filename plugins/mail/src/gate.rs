use std::time::Duration;

use acloud::prelude::*;

pub const FAREWELLS: &str = "farewells";
pub const OUTBOX: &str = "outbox";
pub const RECORDS: &str = "records";
pub const MAILBOXES: &str = "mailboxes";
pub const POSTERS: &str = "posters";
const LOOK_AGAIN: Duration = Duration::from_secs(60);

pub fn call(workers: &str) -> Result<()> {
    ports::tell(workers, "new")
}

pub fn name_of(person: &str) -> String {
    format!("box-{person}")
}

pub fn tell(person: &str) -> Result<()> {
    ports::tell(name_of(person), "changed")
}

#[acloud::service]
pub mod ports {
    use acloud::prelude::*;
    use acloud::service::{Connection, News};

    use super::{FAREWELLS, LOOK_AGAIN, MAILBOXES, OUTBOX, POSTERS, RECORDS};
    use crate::abroad::{Fate, Load};
    use crate::connected::{
        self, At, Brought, Counted, Laid, Looked, Outcome, Signs, Task, Window,
    };
    use crate::farewell::{self, Goodbye};
    use crate::foreign::FarPlace;
    use crate::hall::{read, talk};
    use crate::office::{self, Receiving, errands};
    use crate::posting::{self, Departing, Posted};
    use crate::running::{AT_ONCE, deliver, fetch_all, post};
    use crate::signing::{self, Asked, Found};
    use crate::smtp::{Handed, Reach, Role};
    use crate::store::programs::{self, Line, Marked, Opened, Shown, Since, Totals};
    use crate::store::{self, Hunt, Inside, Marks, Turn};
    use crate::wire::packed::text_of;
    use crate::wire::raw_of;
    use crate::wishes::{self, Done, Next, Order};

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
    pub fn outgoing(errand: i64, start: u64) -> Result<String> {
        Ok(text_of(&errands::piece(errand, start, AT_ONCE)?))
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
        programs::mark(&me()?.id, (folder, uids), &marks, since)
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
    pub fn records() -> Result<Option<Asked>> {
        signing::next()
    }

    #[step]
    pub fn records_found(domain: String, found: Found) -> Result<()> {
        signing::settle(&domain, found)
    }

    #[worker]
    async fn registrar(mut news: News) -> Result<()> {
        news.listen(RECORDS)?;
        while news.next(LOOK_AGAIN).await? {
            while let Some(asked) = records().await? {
                let found = signing::look(&crate::proof::Internet, &asked).await;
                records_found(asked.domain, found).await?;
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

    #[step]
    pub fn goes_on(id: i64, round: i64) -> Result<bool> {
        connected::goes_on(id, round)
    }

    #[step]
    pub fn released(id: i64, round: i64) -> Result<()> {
        connected::release(id, round)
    }

    #[step]
    pub fn lay(id: i64, round: i64, folders: Vec<FarPlace>) -> Result<Vec<Laid>> {
        connected::lay(id, round, folders)
    }

    #[step]
    pub fn look_at(at: At, laid: Laid, counted: Counted) -> Result<Looked> {
        connected::look(&at, &laid, counted)
    }

    #[step]
    pub fn compare(at: At, window: Window) -> Result<Vec<i64>> {
        connected::compare(&at, &window)
    }

    #[step]
    pub fn bring(at: At, mails: Vec<Brought>) -> Result<()> {
        connected::bring(&at, &mails)
    }

    #[step]
    pub fn skip(at: At, uids: Vec<u32>) -> Result<()> {
        connected::skip(&at, &uids)
    }

    #[step]
    pub fn stumble(at: At, uid: u32) -> Result<()> {
        connected::stumble(&at, uid)
    }

    #[step]
    pub fn whole(at: At, counted: Counted) -> Result<()> {
        connected::done(&at, counted)
    }

    #[step]
    pub fn windows(at: At) -> Result<Vec<(i64, i64)>> {
        connected::windows(&at)
    }

    #[step]
    pub fn flags(at: At, found: Vec<(u32, Signs)>) -> Result<()> {
        connected::flags(&at, &found)
    }

    #[step]
    pub fn acquaint(id: i64, round: i64) -> Result<bool> {
        connected::acquaint(id, round)
    }

    #[step]
    pub fn tidy(id: i64, round: i64) -> Result<bool> {
        connected::tidy(id, round)
    }

    #[step]
    pub fn wish(id: i64, round: i64) -> Result<Next> {
        wishes::next(id, round)
    }

    #[step]
    pub fn carried(id: i64, round: i64, order: Order, done: Done) -> Result<bool> {
        wishes::carried(id, round, &order, &done)
    }

    #[step]
    pub fn resolve(id: i64, round: i64, after: i64, is_full: bool) -> Result<Option<i64>> {
        wishes::resolve(id, round, after, is_full)
    }

    #[worker(8)]
    async fn fetchers(mut news: News) -> Result<()> {
        news.listen(MAILBOXES)?;
        while news.next(LOOK_AGAIN).await? {
            fetch_all(&news).await?;
        }
        Ok(())
    }

    #[step]
    pub fn unfiled(id: i64, round: i64) -> Result<Vec<i64>> {
        posting::unfiled(id, round)
    }

    #[step]
    pub fn file(id: i64, round: i64, posting: i64) -> Result<Option<u64>> {
        posting::file(id, round, posting)
    }

    #[step]
    pub fn copy_of(id: i64, round: i64, posting: i64, start: u64) -> Result<String> {
        let some = posting::copy_of(id, round, posting, start, AT_ONCE)?;
        Ok(text_of(&some))
    }

    #[step]
    pub fn filed(id: i64, round: i64, posting: i64) -> Result<()> {
        posting::filed(id, round, posting)
    }

    #[step]
    pub fn parting() -> Result<Option<Departing>> {
        posting::next()
    }

    #[step]
    pub fn parting_piece(id: i64, round: i64, start: u64) -> Result<String> {
        Ok(text_of(&posting::piece(id, round, start, AT_ONCE)?))
    }

    #[step]
    pub fn may_finish(id: i64, round: i64) -> Result<bool> {
        posting::may_finish(id, round)
    }

    #[step]
    pub fn posted(parting: Departing, end: Posted) -> Result<()> {
        posting::settle(&parting, &end)
    }

    #[worker(4)]
    async fn posters(mut news: News) -> Result<()> {
        news.listen(POSTERS)?;
        while news.next(LOOK_AGAIN).await? {
            post(&news).await?;
        }
        Ok(())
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

    #[port(143, secure_later)]
    async fn imap(client: Connection) -> Result<()> {
        read(client, false).await
    }

    #[port(993, secure)]
    async fn imaps(client: Connection) -> Result<()> {
        read(client, true).await
    }
}
