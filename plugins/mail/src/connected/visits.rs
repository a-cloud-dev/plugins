use acloud::db::statement;
use acloud::prelude::*;

use super::queue::hold;
use crate::tables::Connected;

const MOST_OF_A_PERSON: i64 = 2;
const MOST_OF_A_SERVER: i64 = 4;

fn waiting() -> Result<Option<i64>> {
    let found = statement(
        "SELECT id FROM connected one WHERE due_at <= now() AND trouble <> 'refused'
           AND state IN ('looking', 'checking', 'on')
           AND NOT EXISTS (SELECT 1 FROM visit v WHERE v.mailbox = one.id AND v.until > now())
           AND (SELECT count(*) FROM visit v WHERE v.until > now() AND v.person = one.person) < $1
           AND (SELECT count(*) FROM visit v WHERE v.until > now() AND v.server = one.server) < $2
         ORDER BY state = 'on', due_at LIMIT 1 FOR UPDATE SKIP LOCKED",
    );
    let found = found.bind(MOST_OF_A_PERSON).bind(MOST_OF_A_SERVER);
    Ok(found.one::<(i64,)>()?.map(|(id,)| id))
}

fn one_at_a_time() -> Result<()> {
    statement(
        "INSERT INTO posted (person, day, count) VALUES ('fetchers', $1, 1)
         ON CONFLICT (person, day) DO UPDATE SET count = 1",
    )
    .bind(Timestamp::now().unix_seconds() / 86_400)
    .execute()
    .map(|_| ())
}

pub fn begin() -> Result<Option<Connected>> {
    if waiting()?.is_none() {
        return Ok(None);
    }
    one_at_a_time()?;
    statement("DELETE FROM visit WHERE until <= now()").execute()?;
    let Some(id) = waiting()? else {
        return Ok(None);
    };
    statement(
        "UPDATE connected SET round = round + 1, due_at = now() + interval '10 minutes'
         WHERE id = $1",
    )
    .bind(id)
    .execute()?;
    statement(
        "INSERT INTO visit (mailbox, round, person, server, until)
         SELECT id, round, person, server, now() + interval '10 minutes'
         FROM connected WHERE id = $1",
    )
    .bind(id)
    .execute()?;
    Connected::find(id.into())
}

pub fn extend(mailbox: i64, round: i64) -> Result<()> {
    statement(
        "UPDATE visit SET until = now() + interval '10 minutes' WHERE mailbox = $1 AND round = $2",
    )
    .bind(mailbox)
    .bind(round)
    .execute()
    .map(|_| ())
}

pub fn goes_on(mailbox: i64, round: i64) -> Result<bool> {
    let found = statement(
        "SELECT v.until < now() + interval '6 minutes' FROM visit v
         JOIN connected own ON own.id = v.mailbox AND own.round = v.round
         WHERE v.mailbox = $1 AND v.round = $2",
    );
    let found = found.bind(mailbox).bind(round).one::<(bool,)>()?;
    if found == Some((true,)) {
        hold(mailbox, round)?;
    }
    Ok(found.is_some())
}

pub fn release(mailbox: i64, round: i64) -> Result<()> {
    statement("DELETE FROM visit WHERE mailbox = $1 AND round = $2")
        .bind(mailbox)
        .bind(round)
        .execute()
        .map(|_| ())
}

pub fn forget(person: &str) -> Result<()> {
    statement("DELETE FROM visit WHERE person = $1")
        .bind(person.to_owned())
        .execute()
        .map(|_| ())
}
