use acloud::db::statement;
use acloud::prelude::*;

use super::tables::{NewTalk, Talk};
use super::turn::{Turn, numbers};
use crate::mime::Envelope;

const DAYS_FOR_A_SUBJECT: i64 = 30;

fn listed(words: &[String]) -> Result<String> {
    acloud::serde_json::to_string(words).map_err(Error::internal)
}

fn clues(envelope: &Envelope) -> Vec<String> {
    let own = envelope.id.iter().chain(&envelope.answers);
    let mut all: Vec<String> = own
        .chain(&envelope.references)
        .map(|id| id.to_lowercase())
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

fn is_reply(envelope: &Envelope) -> bool {
    envelope.answers.is_some()
        || !envelope.references.is_empty()
        || envelope.topic != envelope.subject.to_lowercase()
}

fn by_subject(turn: &Turn, envelope: &Envelope) -> Result<Option<i64>> {
    if envelope.topic.is_empty() || !is_reply(envelope) {
        return Ok(None);
    }
    let found = statement(
        "SELECT talk FROM letter WHERE person = $1 AND topic = $2
         AND arrived_at > now() - $3 * interval '1 day' ORDER BY arrived_at DESC LIMIT 1",
    )
    .bind(turn.person.clone())
    .bind(envelope.topic.clone())
    .bind(DAYS_FOR_A_SUBJECT)
    .one::<(i64,)>()?;
    Ok(found.map(|(talk,)| talk))
}

fn join(into: i64, others: &[i64]) -> Result<()> {
    let texts = [
        "UPDATE letter SET talk = $1 WHERE talk = ANY(cast(cast($2 AS text) AS bigint[]))",
        "UPDATE clue SET talk = $1 WHERE talk = ANY(cast(cast($2 AS text) AS bigint[]))",
    ];
    for text in texts {
        statement(text).bind(into).bind(numbers(others)).execute()?;
    }
    Ok(())
}

pub struct Found {
    pub talk: i64,
    pub joined: Vec<i64>,
}

pub fn assign(turn: &Turn, envelope: &Envelope) -> Result<Found> {
    let clues = listed(&clues(envelope))?;
    let known = statement(
        "SELECT DISTINCT talk FROM clue WHERE person = $1
         AND clue = ANY(ARRAY(SELECT jsonb_array_elements_text($2::text::jsonb))) ORDER BY 1",
    )
    .bind(turn.person.clone())
    .bind(clues.clone())
    .rows::<(i64,)>()?;
    let mut known = known.into_iter().map(|(talk,)| talk);
    let talk = match known.next() {
        Some(first) => first,
        None => match by_subject(turn, envelope)? {
            Some(talk) => talk,
            None => Talk::insert(NewTalk {
                person: turn.person.clone(),
                seq: turn.seq,
            })?
            .id
            .into(),
        },
    };
    let joined: Vec<i64> = known.collect();
    if !joined.is_empty() {
        join(talk, &joined)?;
    }
    statement(
        "INSERT INTO clue (person, clue, talk)
         SELECT $1, found, $3 FROM jsonb_array_elements_text($2::text::jsonb) found
         ON CONFLICT (person, clue) DO NOTHING",
    )
    .bind(turn.person.clone())
    .bind(clues)
    .bind(talk)
    .execute()?;
    Ok(Found { talk, joined })
}
