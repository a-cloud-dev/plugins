use std::collections::{BTreeSet, HashMap};

use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::messenger::{self as chat, Entry};
use crate::tables::Poll;
use crate::writing::{self, Outcome, Words};

const MOST_OPTIONS: usize = 10;
const LONGEST_QUESTION: usize = 300;
const LONGEST_OPTION: usize = 120;
const MOST_NAMED: usize = 50;
const MOST: u32 = 200;

#[data]
pub struct WantedPoll {
    pub question: String,
    pub options: Vec<String>,
    pub many: bool,
    pub named: bool,
    pub key: String,
}

#[data]
#[derive(Clone)]
pub struct ChoiceView {
    pub text: String,
    pub count: u32,
    pub mine: bool,
    pub names: Vec<String>,
}

#[data]
#[derive(Clone)]
pub struct PollView {
    pub question: String,
    pub choices: Vec<ChoiceView>,
    pub people: u32,
    pub many: bool,
    pub named: bool,
    pub closed: bool,
}

#[data]
struct Ballot {
    person: String,
    choice: usize,
}

fn cleaned(wanted: &WantedPoll) -> Result<(String, Vec<String>)> {
    let line = |text: &String| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let question = line(&wanted.question);
    let mut options: Vec<String> = Vec::new();
    for option in wanted.options.iter().map(line) {
        if !option.is_empty() && !options.contains(&option) {
            options.push(option);
        }
    }
    if question.is_empty() || !(2..=MOST_OPTIONS).contains(&options.len()) {
        return Err(Error::invalid("problem.poll"));
    }
    let is_long = |text: &str, most: usize| text.chars().count() > most;
    if is_long(&question, LONGEST_QUESTION)
        || options.iter().any(|one| is_long(one, LONGEST_OPTION))
    {
        return Err(Error::invalid("problem.tooLong"));
    }
    Ok((question, options))
}

pub fn ask(caller: &Caller, room: &str, wanted: WantedPoll) -> Result<Outcome> {
    let (question, options) = cleaned(&wanted)?;
    let listed: Vec<String> = options.iter().map(|one| format!("- {one}")).collect();
    let words = Words {
        text: format!("{question}\n{}", listed.join("\n")),
        key: wanted.key,
        ..Words::default()
    };
    let outcome = writing::say(caller, room, &words, &[])?;
    let event = outcome.event.clone().ok_or_else(Error::not_found)?;
    acloud::db::statement(
        r#"INSERT INTO "poll" ("event", "room", "person", "question", "options", "many", "named", "closed")
            VALUES ($1, $2, $3, $4, $5, $6, $7, false) ON CONFLICT ("event") DO NOTHING"#,
    )
    .bind(event)
    .bind(room.to_owned())
    .bind(caller.id.clone())
    .bind(question)
    .bind(Json(options))
    .bind(wanted.many)
    .bind(wanted.named)
    .execute()?;
    Ok(outcome)
}

fn seen(caller: &Caller, room: &str, event: &str) -> Result<Entry> {
    chat::events(caller, &[event.to_owned()])?
        .into_iter()
        .find(|entry| entry.room == room && !entry.redacted)
        .ok_or_else(Error::not_found)
}

pub fn vote(caller: &Caller, room: &str, event: &str, chosen: &[usize]) -> Result<()> {
    seen(caller, room, event)?;
    if !chat::open(caller, room)?.can_send {
        return Err(Error::denied());
    }
    let open: Option<(Id, Json<Vec<String>>, bool, bool)> = acloud::db::statement(
        r#"SELECT "id", "options", "many", "closed" FROM "poll" WHERE "event" = $1 FOR UPDATE"#,
    )
    .bind(event.to_owned())
    .one()?;
    let (poll, options, many, closed) = open.ok_or_else(Error::not_found)?;
    if closed {
        return Err(Error::conflict("problem.pollClosed"));
    }
    let chosen: BTreeSet<usize> = chosen.iter().copied().collect();
    if chosen.iter().any(|at| *at >= options.len()) || (!many && chosen.len() > 1) {
        return Err(Error::invalid("problem.poll"));
    }
    acloud::db::statement(r#"DELETE FROM "vote" WHERE "poll" = $1 AND "person" = $2"#)
        .bind(poll)
        .bind(caller.id.clone())
        .execute()?;
    for at in chosen {
        acloud::db::statement(
            r#"INSERT INTO "vote" ("poll", "person", "choice") VALUES ($1, $2, $3)"#,
        )
        .bind(poll)
        .bind(caller.id.clone())
        .bind(i32::try_from(at).map_err(Error::internal)?)
        .execute()?;
    }
    live::room_changed(room)
}

pub fn close(caller: &Caller, room: &str, event: &str) -> Result<()> {
    let entry = seen(caller, room, event)?;
    if entry.person != caller.id {
        return Err(Error::denied());
    }
    let done = acloud::db::statement(r#"UPDATE "poll" SET "closed" = true WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()?;
    if done == 0 {
        return Err(Error::not_found());
    }
    live::room_changed(room)
}

pub fn is_poll(event: &str) -> Result<bool> {
    Ok(Poll::query().filter(Poll::EVENT.eq(event)).count()? > 0)
}

pub fn of_room(
    me: &str,
    room: &str,
    names: &HashMap<String, String>,
) -> Result<HashMap<String, PollView>> {
    let polls = Poll::query()
        .filter(Poll::ROOM.eq(room))
        .order_by_desc("id")
        .page(Page {
            offset: 0,
            limit: MOST,
        })
        .all()?;
    if polls.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<Id> = polls.iter().map(|poll| poll.id).collect();
    let given: Vec<(Id, Json<Vec<Ballot>>)> = acloud::db::statement(
        r#"SELECT "poll", jsonb_agg(jsonb_build_object('person', "person", 'choice', "choice") ORDER BY "id")
            FROM "vote" WHERE "poll" = ANY(ARRAY(SELECT (jsonb_array_elements_text($1::jsonb))::bigint))
            GROUP BY "poll""#,
    )
    .bind(Json(ids))
    .rows()?;
    let mut given: HashMap<Id, Vec<Ballot>> = given
        .into_iter()
        .map(|(poll, ballots)| (poll, ballots.0))
        .collect();
    Ok(polls
        .into_iter()
        .map(|poll| {
            let ballots = given.remove(&poll.id).unwrap_or_default();
            (poll.event.clone(), view(poll, &ballots, me, names))
        })
        .collect())
}

fn view(poll: Poll, ballots: &[Ballot], me: &str, names: &HashMap<String, String>) -> PollView {
    let people: BTreeSet<&str> = ballots.iter().map(|one| one.person.as_str()).collect();
    let count = |number: usize| u32::try_from(number).unwrap_or(u32::MAX);
    let choices = poll.options.0.into_iter().enumerate().map(|(at, text)| {
        let given: Vec<&str> = ballots
            .iter()
            .filter(|one| one.choice == at)
            .map(|one| one.person.as_str())
            .collect();
        let known = given
            .iter()
            .filter_map(|person| names.get(*person).cloned());
        ChoiceView {
            text,
            count: count(given.len()),
            mine: given.contains(&me),
            names: known
                .take(if poll.named { MOST_NAMED } else { 0 })
                .collect(),
        }
    });
    PollView {
        choices: choices.collect(),
        question: poll.question,
        people: count(people.len()),
        many: poll.many,
        named: poll.named,
        closed: poll.closed,
    }
}

pub fn forget(event: &str) -> Result<()> {
    acloud::db::statement(
        r#"DELETE FROM "vote" WHERE "poll" IN (SELECT "id" FROM "poll" WHERE "event" = $1)"#,
    )
    .bind(event.to_owned())
    .execute()?;
    acloud::db::statement(r#"DELETE FROM "poll" WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()
        .map(drop)
}
