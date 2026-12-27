use acloud::Subject;
use acloud::directory::{self, Party};
use acloud::notifications::Notification;
use acloud::prelude::*;

use super::address::{People, address};
use super::deliver::deliver;
use super::original::{Original, is_guest, original};
use super::prepare::prepare;
use super::read::{events_mut, head};
use crate::around;
use crate::ical::may_invite;
use crate::ical::tree::{Node, Prop};
use crate::store::{self, Access, Condition, Fault, Held, News, Outcome};

pub const MOST_FORWARDED: usize = 50;
const NOT_WISHED: Fault = Fault::Denied("The organizer does not want guests to invite others");

struct Asked {
    boss: Party,
    guests: Vec<(Party, String)>,
}

fn known(guests: &[&str]) -> Outcome<Vec<(Party, String)>> {
    if guests.is_empty() || guests.len() > MOST_FORWARDED {
        let reason = "name between one and 50 people";
        return Err(Fault::Invalid(reason.to_owned()));
    }
    let grantees = guests
        .iter()
        .map(|guest| acloud::sharing::Grantee::User((*guest).to_owned()));
    let parties = directory::lookup(&grantees.collect::<Vec<_>>())?;
    let ids: Vec<&str> = parties.iter().map(|party| party.id.as_str()).collect();
    let accounts = store::accounts(&ids)?;
    let found: Vec<(Party, String)> = parties
        .into_iter()
        .zip(accounts)
        .filter_map(|(party, account)| Some((party, account?)))
        .collect();
    if found.len() == guests.len() {
        return Ok(found);
    }
    Err(Fault::Invalid("nobody has this name".to_owned()))
}

fn with_guests(root: &mut Node, asked: &Asked, people: &People) -> Vec<String> {
    let new = asked
        .guests
        .iter()
        .filter(|(guest, _)| guest.id != asked.boss.id && !is_guest(root, &guest.id, people));
    let new: Vec<&(Party, String)> = new.collect();
    for event in events_mut(root) {
        for (guest, account) in &new {
            event.push(
                Prop::new("ATTENDEE", &[], &address(account))
                    .with_param("CN", &crate::ical::quote(&guest.name))
                    .with_param("ROLE", "REQ-PARTICIPANT")
                    .with_param("PARTSTAT", "NEEDS-ACTION")
                    .with_param("RSVP", "TRUE"),
            );
        }
    }
    new.iter().map(|(guest, _)| guest.name.clone()).collect()
}

fn tell_organizer(held: &Held, text: &str, names: &[String]) -> Outcome<()> {
    let calendar = &held.calendar;
    if !store::watched_by(calendar, &calendar.owner)?.has(News::Changed) {
        return Ok(());
    }
    let facts = store::facts(text)?;
    let about = Subject::new("calendar", calendar.id);
    Notification::new("forwarded", about, around::path_of(&facts))
        .argument("who", me()?.name)
        .argument("guests", names.join(", "))
        .argument("title", &facts.title)
        .key(format!("forwarded-{}-{}", facts.uid, Uuid::random()))
        .send(std::slice::from_ref(&calendar.owner))?;
    Ok(())
}

pub fn forward(access: &Access, name: &str, guests: &[&str]) -> Outcome<()> {
    let own = store::one(access, name)?;
    let Original {
        boss,
        held,
        mut root,
    } = original(&own.data)?;
    let asked = Asked {
        boss,
        guests: known(guests)?,
    };
    if !head(&root).is_some_and(may_invite) {
        return Err(NOT_WISHED);
    }
    let people = People::named_in(&[Some(&root)])?;
    let names = with_guests(&mut root, &asked, &people);
    if names.is_empty() {
        return Ok(());
    }
    let prepared = prepare(
        &asked.boss.id,
        Some(&held.object.data),
        Some(&root.render()),
    )?;
    let text = prepared.text.ok_or(Fault::NotFound)?;
    store::whole(|| {
        let etag = Condition::OneOf(vec![held.object.head.etag()]);
        store::put(&held.calendar, &held.object.head.name, &text, &etag)?;
        store::tell(&held.calendar)?;
        deliver(&prepared.letters)?;
        tell_organizer(&held, &text, &names)
    })
}
