use std::collections::BTreeSet;

use acloud::serde_json::{Value, json};

use super::Turn;
use super::talk::{Sent, View};
use crate::matrix::events::{self, Place};
use crate::matrix::house::{Member, Room, Standing};
use crate::matrix::marks::{Seen, boundary};
use crate::matrix::names;
use crate::matrix::sync::{Filter, HEROES, Round, Slice};
use crate::matrix::wire::Answered;

fn round<'a>(turn: &'a Turn<'_>, limit: u32) -> Round<'a> {
    Round {
        house: turn.house,
        server: turn.server,
        me: turn.me,
        filter: Filter { limit, lazy: true },
        purse: &turn.purse,
    }
}

fn heroes(turn: &Turn, members: &[Member]) -> Vec<Value> {
    members
        .iter()
        .filter(|one| one.person.id != turn.me.person.id)
        .take(HEROES)
        .map(|one| json!({ "user_id": names::user(&one.person.id, turn.server), "displayname": one.person.name }))
        .collect()
}

fn invited(turn: &Turn, room: &Room) -> Answered<Value> {
    let told = round(turn, 1).invited(room)?;
    Ok(json!({
        "initial": true,
        "is_dm": room.direct,
        "invite_state": told["invite_state"]["events"],
        "bump_stamp": room.heard,
    }))
}

pub fn left(turn: &Turn, room: &str) -> Answered<Value> {
    let parting: Vec<Value> = round(turn, 1).parting(room)?.into_iter().collect();
    Ok(
        json!({ "initial": false, "limited": false, "timeline": parting, "required_state": parting }),
    )
}

fn facts(turn: &Turn, place: &Place, view: &View, (slice, whole): (&Slice, bool)) -> Vec<Value> {
    let me = names::user(&turn.me.person.id, turn.server);
    let speakers: BTreeSet<String> = slice
        .said
        .iter()
        .map(|one| names::user(&one.person, turn.server))
        .collect();
    if whole {
        let mut all = events::state(place);
        all.retain(|fact| view.wants(fact, &me, &speakers));
        return all;
    }
    let mut found: Vec<Value> = place
        .members
        .iter()
        .map(|one| events::member(place, one))
        .filter(|fact| {
            fact["state_key"]
                .as_str()
                .is_some_and(|key| speakers.contains(key))
        })
        .collect();
    found.extend(events::events(place, &slice.said));
    found.retain(|fact| view.wants(fact, &me, &speakers));
    found
}

fn joined(turn: &Turn, room: &Room, view: &View, sent: Option<&Sent>) -> Answered<Value> {
    let sent = sent.filter(|sent| sent.seen.joined);
    let is_wider = sent.is_some_and(|sent| view.limit > sent.view.limit);
    let seen: Option<&Seen> = sent.filter(|_| !is_wider).map(|sent| &sent.seen);
    let round = round(turn, view.limit);
    let slice = if view.limit == 0 {
        Slice {
            said: Vec::new(),
            limited: false,
        }
    } else {
        round.slice(room, seen)?
    };
    let members = turn.house.members(&room.id)?;
    let place = Place {
        server: turn.server,
        room,
        members: &members,
    };
    let is_new_view = sent.is_none_or(|sent| !view.facts.is_subset(&sent.view.facts));
    let whole = is_new_view || slice.limited || view.limit == 0;
    let count = |standing: Standing| {
        members
            .iter()
            .filter(|one| one.standing == standing)
            .count()
    };
    let timeline = events::events(&place, &slice.said);
    turn.purse.spend(&timeline);
    let mut told = json!({
        "initial": sent.is_none(),
        "is_dm": room.direct,
        "required_state": facts(turn, &place, view, (&slice, whole)),
        "timeline": timeline,
        "limited": slice.limited,
        "num_live": seen.map_or(0, |_| slice.said.len()),
        "joined_count": count(Standing::Joined),
        "invited_count": count(Standing::Invited),
        "notification_count": room.unread,
        "highlight_count": room.mentions,
        "bump_stamp": room.heard,
    });
    if room.name.is_empty() || room.direct {
        told["heroes"] = json!(heroes(turn, &members));
    } else {
        told["name"] = json!(room.name);
    }
    if let Some(from) = slice.start(room) {
        told["prev_batch"] = json!(boundary(from));
    }
    if is_wider {
        told["expanded_timeline"] = json!(true);
        told["unstable_expanded_timeline"] = json!(true);
    }
    Ok(told)
}

fn is_news(room: &Room, view: &View, sent: &Sent) -> bool {
    if room.standing == Standing::Invited {
        return sent.seen.joined;
    }
    !sent.seen.joined
        || room.last != sent.seen.last
        || (room.unread, room.mentions) != sent.unread
        || view.limit > sent.view.limit
        || !view.facts.is_subset(&sent.view.facts)
}

pub fn told(turn: &Turn, room: &Room, view: &View, sent: Option<&Sent>) -> Answered<Option<Value>> {
    if sent.is_some_and(|sent| !is_news(room, view, sent)) {
        return Ok(None);
    }
    let news = match room.standing {
        Standing::Invited => invited(turn, room)?,
        Standing::Joined => joined(turn, room, view, sent)?,
    };
    Ok(Some(news))
}
