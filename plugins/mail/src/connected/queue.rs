use acloud::db::statement;
use acloud::prelude::*;

use super::account::{ASKING, CHECKING, LOOKING, REFUSED, UNFOUND};
use super::providers::{self, MICROSOFT};
use super::{ON, is_allowed, owner};
use crate::gate;
use crate::store;
use crate::tables::Connected;
use crate::wishes;

const PAUSE: i64 = 300;
const SOON: i64 = 60;
const MOST_OF_A_PERSON: i64 = 2;
const MOST_OF_A_SERVER: i64 = 4;
pub const FIRST_LOOK: i64 = 60;
const PAUSES: [i64; 4] = [60, 300, 900, 3600];
const PATIENT: i32 = 3;
const UNREACHABLE: &str = "unreachable";
const UNSUITED: &str = "unsuited";

#[data]
#[derive(Clone)]
pub struct Task {
    pub id: i64,
    pub round: i64,
    pub server: String,
    pub login: String,
    pub domain: String,
    pub is_looking: bool,
    pub is_brief: bool,
}

impl Task {
    pub fn key(&self) -> String {
        owner(self.id.into())
    }
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Found { server: String, outlet: String },
    Unfound,
    Closed,
    SignedIn,
    Refused,
    Unreachable,
    Unsuited,
    Busy,
    Fetched(bool),
    Carried,
}

fn waiting() -> Result<Option<i64>> {
    let found = statement(
        "SELECT id FROM connected one WHERE due_at <= now() AND trouble <> 'refused'
           AND state IN ('looking', 'checking', 'on')
           AND (SELECT count(*) FROM connected busy WHERE busy.id <> one.id
             AND busy.busy_until > now() AND busy.person = one.person) < $1
           AND (SELECT count(*) FROM connected busy WHERE busy.id <> one.id
             AND busy.busy_until > now() AND busy.server = one.server) < $2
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

fn begin(id: i64) -> Result<Option<(i64,)>> {
    statement(
        "UPDATE connected SET round = round + 1, due_at = now() + interval '10 minutes',
           busy_until = now() + interval '10 minutes' WHERE id = $1 RETURNING id",
    )
    .bind(id)
    .one::<(i64,)>()
}

pub fn claim() -> Result<Option<Task>> {
    if !is_allowed()? {
        return Ok(None);
    }
    if waiting()?.is_none() {
        return Ok(None);
    }
    one_at_a_time()?;
    let claimed = waiting()?.map_or(Ok(None), begin)?;
    let Some(row) = claimed.map_or(Ok(None), |(id,)| Connected::find(id.into()))? else {
        return Ok(None);
    };
    let now = Timestamp::now().unix_seconds();
    let is_fresh = |at: Timestamp| now - at.unix_seconds() < SOON;
    Ok(Some(Task {
        is_brief: row.copied
            && row.fetched_at.is_some_and(is_fresh)
            && wishes::is_due(row.id.into())?,
        id: row.id.into(),
        round: row.round,
        server: row.server,
        login: row.login,
        domain: store::parse_address(&row.address).map_or_else(String::new, |mark| mark.domain),
        is_looking: row.state == LOOKING,
    }))
}

pub fn hurry(person: &str) -> Result<()> {
    let hurried = statement(
        "UPDATE connected SET due_at = now() WHERE person = $1 AND state = 'on' AND trouble = ''
           AND due_at > now() AND due_at <= now() + $2 * interval '1 second'
           AND fetched_at < now() - $3 * interval '1 second'",
    )
    .bind(person.to_owned())
    .bind(PAUSE)
    .bind(SOON)
    .execute()?;
    match hurried > 0 && is_allowed()? {
        true => gate::call(gate::MAILBOXES),
        false => Ok(()),
    }
}

pub fn look_soon(id: i64) -> Result<()> {
    statement(
        "UPDATE connected SET due_at = now() + $2 * interval '1 second' WHERE id = $1
           AND state = 'on' AND due_at > now() + $2 * interval '1 second'
           AND due_at <= now() + $3 * interval '1 second'",
    )
    .bind(id)
    .bind(FIRST_LOOK + 5)
    .bind(PAUSE)
    .execute()
    .map(|_| ())
}

pub fn hold(id: i64, round: i64) -> Result<Connected> {
    let held = statement(
        "UPDATE connected SET due_at = now() + interval '10 minutes',
           busy_until = now() + interval '10 minutes' WHERE id = $1 AND round = $2 RETURNING id",
    )
    .bind(id)
    .bind(round)
    .one::<(i64,)>()?;
    if held.is_none() || !is_allowed()? {
        return Err(Error::conflict("somebody else is at this mailbox"));
    }
    Connected::find(id.into())?.ok_or_else(Error::not_found)
}

struct Next {
    state: String,
    trouble: String,
    tries: i32,
    wait: i64,
}

fn next(row: &Connected, outcome: &Outcome) -> Next {
    let is_on = row.state == ON;
    let same = |wait| Next {
        state: row.state.clone(),
        trouble: row.trouble.clone(),
        tries: row.tries,
        wait,
    };
    let now = |state: &str, trouble: &str| Next {
        state: state.to_owned(),
        trouble: trouble.to_owned(),
        tries: 0,
        wait: PAUSE,
    };
    match outcome {
        Outcome::Found { .. } => now(ASKING, ""),
        Outcome::Unfound => now(UNFOUND, ""),
        Outcome::Closed => now(UNFOUND, MICROSOFT),
        Outcome::SignedIn => now(ON, ""),
        Outcome::Refused => now(if is_on { ON } else { ASKING }, REFUSED),
        Outcome::Unreachable if !is_on => now(ASKING, UNREACHABLE),
        Outcome::Unsuited if !is_on => now(ASKING, UNSUITED),
        Outcome::Unreachable | Outcome::Unsuited => {
            let tries = row.tries.saturating_add(1);
            let place = usize::try_from(row.tries)
                .unwrap_or(0)
                .min(PAUSES.len() - 1);
            Next {
                trouble: match tries >= PATIENT {
                    true => UNREACHABLE.to_owned(),
                    false => row.trouble.clone(),
                },
                tries,
                ..same(PAUSES[place])
            }
        }
        Outcome::Busy => same(SOON),
        Outcome::Fetched(true) => now(ON, ""),
        Outcome::Carried => Next {
            wait: SOON,
            ..now(ON, "")
        },
        Outcome::Fetched(false) => Next {
            wait: 0,
            ..now(ON, "")
        },
    }
}

pub fn settle(id: i64, round: i64, outcome: &Outcome) -> Result<()> {
    let row = hold(id, round)?;
    let mut next = next(&row, outcome);
    if matches!(outcome, Outcome::Fetched(_) | Outcome::Carried) && wishes::is_due(id)? {
        next.wait = 0;
    }
    if let Outcome::Found { server, outlet } = outcome {
        statement("UPDATE connected SET server = $2, outlet = $3, login = $4 WHERE id = $1")
            .bind(id)
            .bind(server.clone())
            .bind(outlet.clone())
            .bind(providers::login(server, &row.address))
            .execute()?;
    }
    let is_new = row.state == CHECKING && next.state == ON;
    let is_told = row.state != next.state || row.trouble != next.trouble;
    let is_whole = *outcome == Outcome::Fetched(true);
    statement(
        "UPDATE connected SET state = $2, trouble = $3, tries = $4, busy_until = NULL,
           due_at = now() + $5 * interval '1 second', copied = copied OR $6,
           fetched_at = CASE WHEN $7 THEN now() ELSE fetched_at END WHERE id = $1",
    )
    .bind(id)
    .bind(next.state)
    .bind(next.trouble)
    .bind(next.tries)
    .bind(match outcome {
        Outcome::SignedIn => 2 * PAUSE,
        _ => next.wait,
    })
    .bind(is_whole)
    .bind(matches!(outcome, Outcome::Fetched(_)))
    .execute()?;
    if is_new {
        store::Box::open(&owner(row.id))?;
    }
    match is_told || is_whole && !row.copied {
        true => acloud::live::changed(crate::hooks::boxes(&row.person)),
        false => Ok(()),
    }
}
