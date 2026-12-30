use std::collections::HashMap;
use std::time::Duration;

use acloud::prelude::*;

use crate::context::Caller;
use crate::frame::{Status, statuses};
use crate::live;
use crate::messenger;
use crate::tables::Pulse;

pub const AUTOMATIC: &str = "available";
const GONE_AFTER: Duration = Duration::from_secs(150);
const AWAY_AFTER: Duration = Duration::from_secs(300);
const QUIET: Duration = Duration::from_secs(30);
const MOST_SHOWN: usize = 200;

#[data]
pub struct Shown {
    pub room: String,
    pub presence: String,
}

#[data]
pub struct Beat {
    pub active: bool,
    #[serde(default)]
    pub shown: Vec<Shown>,
}

pub fn beat(person: &str, is_active: bool) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "pulse" ("person", "seen_at", "active_at") VALUES ($1, now(), now())
            ON CONFLICT ("tenant", "person") DO UPDATE SET "seen_at" = now(),
                "active_at" = CASE WHEN $2 THEN now() ELSE "pulse"."active_at" END
            WHERE "pulse"."seen_at" < $3
                OR ($2 AND "pulse"."active_at" < $3)"#,
    )
    .bind(person.to_owned())
    .bind(is_active)
    .bind(Timestamp::now().minus(QUIET))
    .execute()
    .map(drop)
}

fn told(pulse: &Pulse, now: Timestamp) -> &'static str {
    if pulse.seen_at.plus(GONE_AFTER) < now {
        "offline"
    } else if pulse.active_at.plus(AWAY_AFTER) < now {
        "away"
    } else {
        AUTOMATIC
    }
}

pub fn fill(people: &[String], known: &mut HashMap<String, Status>) -> Result<()> {
    let open: Vec<String> = people
        .iter()
        .filter(|person| {
            known
                .get(*person)
                .is_none_or(|status| status.presence == AUTOMATIC)
        })
        .cloned()
        .collect();
    if open.is_empty() {
        return Ok(());
    }
    let now = Timestamp::now();
    let pulses: HashMap<String, &str> = Pulse::query()
        .filter(Pulse::PERSON.is_in(open.iter().cloned()))
        .all()?
        .into_iter()
        .map(|pulse| (pulse.person.clone(), told(&pulse, now)))
        .collect();
    for person in open {
        let presence = pulses.get(&person).copied().unwrap_or("offline");
        presence.clone_into(&mut known.entry(person).or_default().presence);
    }
    Ok(())
}

pub fn listen(caller: &Caller, beat_of: &Beat) -> Result<()> {
    beat(&caller.id, beat_of.active)?;
    crate::lookout::seen(caller)?;
    messenger::even_out_some(caller)?;
    let shown = beat_of.shown.iter().take(MOST_SHOWN);
    let shown: HashMap<&str, &str> = shown
        .map(|one| (one.room.as_str(), one.presence.as_str()))
        .collect();
    if shown.is_empty() {
        return Ok(());
    }
    let rooms: Vec<String> = shown.keys().map(|room| (*room).to_owned()).collect();
    let others = messenger::others(caller, &rooms)?;
    let people: Vec<String> = others.iter().map(|(_, person, _)| person.clone()).collect();
    let known = statuses(&people)?;
    let is_changed = others.iter().any(|(room, person, _)| {
        let now = known.get(person).map(|status| status.presence.as_str());
        now != shown.get(room.as_str()).copied()
    });
    if is_changed {
        live::inbox_changed(&caller.id)?;
    }
    Ok(())
}
