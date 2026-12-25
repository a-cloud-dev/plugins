use std::collections::BTreeMap;

use acloud::Result;

use super::model::{EventFields, EventPatch, Participant};
use super::read::{diff, exdate_keys, fields, key_of};
use super::time::{When, format_local, parse_local};
use super::tree::{Item, Node};
use super::write;

fn is_exception(node: &Node) -> bool {
    node.name == "VEVENT" && node.get("RECURRENCE-ID").is_some()
}

pub(super) fn drop_all(root: &mut Node) {
    root.items
        .retain(|item| !matches!(item, Item::Node(node) if is_exception(node)));
    for event in root.nodes_mut().filter(|node| node.name == "VEVENT") {
        for name in ["EXDATE", "RDATE", "EXRULE"] {
            event.remove(name);
        }
    }
}

fn unless_own<T: Clone, O>(wanted: &Option<T>, own: &Option<O>) -> Option<T> {
    wanted.clone().filter(|_| own.is_none())
}

type Guests = BTreeMap<String, Participant>;

fn guests(before: &Guests, wanted: &Guests, own: &Guests) -> Guests {
    let is_kept = |key: &String| wanted.contains_key(key) || !before.contains_key(key);
    let kept = own.iter().filter(|(key, _)| is_kept(key));
    let kept = kept.map(|(key, person)| {
        let mut person = person.clone();
        let roles = |all: &Guests| all.get(key).map(|one| one.roles.clone());
        if let Some(next) = roles(wanted).filter(|next| roles(before).as_ref() != Some(next)) {
            person.roles = next;
        }
        (key.clone(), person)
    });
    let is_new = |key: &String| !before.contains_key(key) && !own.contains_key(key);
    let new = wanted.iter().filter(|(key, _)| is_new(key));
    let new = new.map(|(key, person)| (key.clone(), person.clone()));
    kept.chain(new).collect()
}

fn inherited(wanted: &EventPatch, own: &EventPatch, start: &str) -> EventPatch {
    let times = own.start.is_none().then_some(wanted);
    EventPatch {
        title: unless_own(&wanted.title, &own.title),
        description: unless_own(&wanted.description, &own.description),
        rich_description: unless_own(&wanted.rich_description, &own.rich_description),
        location: unless_own(&wanted.location, &own.location),
        start: times.map(|_| start.to_owned()),
        time_zone: times.and_then(|patch| unless_own(&patch.time_zone, &own.time_zone)),
        end_time_zone: times.and_then(|patch| unless_own(&patch.end_time_zone, &own.end_time_zone)),
        duration: times.and_then(|patch| unless_own(&patch.duration, &own.duration)),
        show_without_time: times
            .and_then(|patch| unless_own(&patch.show_without_time, &own.show_without_time)),
        status: unless_own(&wanted.status, &own.status),
        free_busy_status: unless_own(&wanted.free_busy_status, &own.free_busy_status),
        privacy: unless_own(&wanted.privacy, &own.privacy),
        color: unless_own(&wanted.color, &own.color),
        participants: unless_own(&wanted.participants, &own.participants),
        links: unless_own(&wanted.links, &own.links),
        alerts: unless_own(&wanted.alerts, &own.alerts),
        kind: unless_own(&wanted.kind, &own.kind),
        buffer_before: unless_own(&wanted.buffer_before, &own.buffer_before),
        buffer_after: unless_own(&wanted.buffer_after, &own.buffer_after),
        guests_may_invite: unless_own(&wanted.guests_may_invite, &own.guests_may_invite),
        guests_may_see: unless_own(&wanted.guests_may_see, &own.guests_may_see),
        guests_may_change: unless_own(&wanted.guests_may_change, &own.guests_may_change),
    }
}

pub(super) struct Moved<'a> {
    pub before: &'a EventFields,
    pub from: &'a When,
    pub to: &'a When,
}

impl Moved<'_> {
    fn place(&self, key: &str) -> Result<When> {
        let local = parse_local(key)? + (self.to.local() - self.from.local());
        Ok(self.to.with_local(local))
    }

    fn follow_days_off(&self, head: &mut Node, zone: Option<&str>) -> Result<()> {
        let places = exdate_keys(head, zone)
            .iter()
            .map(|key| self.place(key))
            .collect::<Result<Vec<_>>>()?;
        head.remove("EXDATE");
        for place in places {
            head.push(place.prop("EXDATE"));
        }
        Ok(())
    }

    fn follow_one(&self, node: &mut Node, zone: Option<&str>, patch: &EventPatch) -> Result<()> {
        let Some(when) = node
            .get("RECURRENCE-ID")
            .and_then(|prop| When::parse(prop).ok())
        else {
            return Ok(());
        };
        let key = key_of(&when, zone);
        let own = diff(self.before, &fields(node)?, &key);
        let place = self.place(&key)?;
        let mut next = inherited(patch, &own, &format_local(place.local()));
        if let Some((wanted, own)) = patch.participants.as_ref().zip(own.participants.as_ref()) {
            next.participants = Some(guests(&self.before.participants, wanted, own));
        }
        write::apply(node, &next)?;
        node.replace(place.prop("RECURRENCE-ID"));
        Ok(())
    }

    pub(super) fn follow(&self, root: &mut Node, patch: &EventPatch) -> Result<()> {
        let zone = self.from.zone_name();
        for node in root.nodes_mut().filter(|node| node.name == "VEVENT") {
            if is_exception(node) {
                self.follow_one(node, zone.as_deref(), patch)?;
            } else {
                self.follow_days_off(node, zone.as_deref())?;
            }
        }
        Ok(())
    }
}
