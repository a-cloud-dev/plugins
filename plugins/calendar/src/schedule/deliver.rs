use acloud::Subject;
use acloud::notifications::Notification;
use acloud::prelude::*;

use super::address::{People, key_of, organizer};
use super::compare::{NOT_TOLD, STATUS};
use super::news;
use super::prepare::{Letter, What};
use super::read::{events_mut, head};
use crate::around;
use crate::ical::tree::{Item, Node, Prop, parse};
use crate::ical::{Said, is_beside, may_see, remind, said, without_word};
use crate::settings;
use crate::store::{self, Calendar, Condition, Fault, Held, News, Outcome};

type Delivered = (Calendar, String);

const FOREIGN: Fault = Fault::Denied("Somebody else organizes this event");

fn boss(root: &Node) -> Option<String> {
    key_of(&organizer(head(root)?)?.value)
}

fn is_of_same_boss(one: &Node, other: &Node) -> Result<bool> {
    let people = People::named_in(&[Some(one), Some(other)])?;
    let both = boss(one).zip(boss(other));
    Ok(both.is_some_and(|(one, other)| people.is_same(&one, &other)))
}

fn read(data: &str) -> Outcome<Node> {
    parse(data).map_err(|error| Fault::Invalid(error.to_string()))
}

fn message(method: &str, data: &str) -> String {
    let start = "BEGIN:VCALENDAR\r\n";
    let kept = data
        .split_inclusive("\r\n")
        .filter(|line| !line.to_ascii_uppercase().starts_with("METHOD:"))
        .collect::<String>();
    kept.replacen(start, &format!("{start}METHOD:{method}\r\n"), 1)
}

fn without_notes_of_others(root: &mut Node, person: &str) -> Result<()> {
    let people = People::named_in(&[Some(root)])?;
    for event in events_mut(root) {
        event.map_props(|prop| {
            let is_told = is_beside(prop) && !people.is(person, &prop.value);
            is_told.then(|| without_word(prop.clone()))
        });
    }
    Ok(())
}

fn without_other_guests(root: &mut Node, person: &str) -> Result<()> {
    if head(root).is_none_or(may_see) {
        return Ok(());
    }
    let people = People::named_in(&[Some(root)])?;
    let boss = boss(root);
    for event in events_mut(root) {
        event.retain_props(|prop| {
            prop.name != "ATTENDEE" || people.is(person, &prop.value) || key_of(&prop.value) == boss
        });
    }
    Ok(())
}

fn without_personal(root: &mut Node) {
    for event in events_mut(root) {
        event
            .items
            .retain(|item| !matches!(item, Item::Node(child) if child.name == "VALARM"));
        event.map_props(|prop| {
            let is_marked = prop.param(STATUS).is_some() || prop.param(NOT_TOLD).is_some();
            let is_person = matches!(prop.name.as_str(), "ATTENDEE" | "ORGANIZER");
            (is_person && is_marked)
                .then(|| prop.clone().without_param(STATUS).without_param(NOT_TOLD))
        });
    }
}

fn keep_personal(current: &Node, incoming: &mut Node) {
    let Some(old) = head(current) else {
        return;
    };
    let alarms: Vec<Node> = old
        .nodes()
        .filter(|child| child.name == "VALARM")
        .cloned()
        .collect();
    for event in events_mut(incoming).filter(|event| event.get("RECURRENCE-ID").is_none()) {
        event.items.extend(alarms.iter().cloned().map(Item::Node));
        if let Some(prop) = old.get("TRANSP") {
            event.replace(prop.clone());
        }
    }
}

fn keep(calendar: &Calendar, name: &str, data: &str) -> Outcome<()> {
    store::put(calendar, name, data, &Condition::Always)?;
    store::tell(calendar)
}

fn request(letter: &Letter, data: &str) -> Outcome<Option<Delivered>> {
    let mut root = read(data)?;
    boss(&root).ok_or(Fault::NotFound)?;
    without_personal(&mut root);
    without_notes_of_others(&mut root, &letter.to)?;
    without_other_guests(&mut root, &letter.to)?;
    let (calendar, name) = match store::held(&letter.to, &letter.uid)? {
        Some(Held { calendar, object }) => {
            let current = read(&object.data)?;
            if !is_of_same_boss(&current, &root)? {
                return Err(FOREIGN);
            }
            keep_personal(&current, &mut root);
            (calendar, object.head.name)
        }
        None => {
            let calendar = store::first(&letter.to)?;
            let name = store::free_name(&calendar, &letter.uid)?;
            let own = settings::of(&letter.to)?.reminders_for(&calendar.id.to_string());
            for event in events_mut(&mut root) {
                remind(event, |is_whole_day| own.at(is_whole_day));
            }
            (calendar, name)
        }
    };
    let text = root.render();
    keep(&calendar, &name, &text)?;
    let message = message("REQUEST", &text);
    store::leave_letter(&letter.to, "REQUEST", &letter.uid, message)?;
    Ok(Some((calendar, text)))
}

fn cancel(letter: &Letter, data: &str) -> Outcome<Option<Delivered>> {
    let Some(Held { calendar, object }) = store::held(&letter.to, &letter.uid)? else {
        return Ok(None);
    };
    let incoming = read(data)?;
    let mut copy = read(&object.data)?;
    if !is_of_same_boss(&copy, &incoming)? {
        return Err(FOREIGN);
    }
    let sequence = head(&incoming)
        .and_then(|event| event.get("SEQUENCE"))
        .map_or("0", |prop| prop.value.as_str());
    for event in events_mut(&mut copy) {
        event.replace(Prop::new("STATUS", &[], "CANCELLED"));
        event.replace(Prop::new("SEQUENCE", &[], sequence));
    }
    let text = copy.render();
    keep(&calendar, &object.head.name, &text)?;
    let message = message("CANCEL", &text);
    store::leave_letter(&letter.to, "CANCEL", &letter.uid, message)?;
    Ok(Some((calendar, text)))
}

fn heard(root: Node, said: &Said, is_from: impl Fn(&str) -> bool) -> Result<Option<Node>> {
    let opened = match &said.date {
        Some(key) => said::with_date(root, key)?,
        None => Some(root),
    };
    let told = (said.answer.as_str(), &said.word);
    Ok(opened.and_then(|mut root| {
        said::answer(&mut root, said.date.as_deref(), is_from, told).then_some(root)
    }))
}

fn reply(letter: &Letter, from: &str, said: &[Said]) -> Outcome<Option<Delivered>> {
    let Some(Held { calendar, object }) = store::held(&letter.to, &letter.uid)? else {
        return Ok(None);
    };
    let mut root = read(&object.data)?;
    let people = People::named_in(&[Some(&root)])?;
    let organizer = boss(&root);
    let organizer = organizer.and_then(|key| people.find(&key));
    if organizer.is_none_or(|party| party.id != letter.to) {
        return Err(FOREIGN);
    }
    let is_from = |address: &str| people.is(from, address);
    let mut is_heard = false;
    for one in said {
        if let Some(next) = heard(root.clone(), one, is_from)? {
            root = next;
            is_heard = true;
        }
    }
    if !is_heard {
        return Ok(None);
    }
    let text = root.render();
    keep(&calendar, &object.head.name, &text)?;
    let message = message("REPLY", &text);
    store::leave_letter(&letter.to, "REPLY", &letter.uid, message)?;
    Ok(Some((calendar, text)))
}

fn announce(
    letter: &Letter,
    said: Option<&Said>,
    (calendar, data): &Delivered,
    who: &Actor,
) -> Outcome<()> {
    let (kind, news) = match &letter.what {
        What::Request { is_new: true, .. } => ("invited", News::Added),
        What::Request { .. } => ("changed", News::Changed),
        What::Cancel { .. } => ("cancelled", News::Removed),
        What::Reply { .. } if said.is_some_and(|one| one.word.proposed.is_some()) => {
            ("proposed", News::Answered)
        }
        What::Reply { .. } => ("answered", News::Answered),
    };
    let facts = store::facts(data)?;
    if news != News::Answered {
        news::tell_others(calendar, news, &facts)?;
    }
    if letter.to == who.id || !store::watched_by(calendar, &letter.to)?.has(news) {
        return Ok(());
    }
    let date = said.and_then(|one| one.date.as_deref());
    let about = Subject::new("calendar", calendar.id);
    Notification::new(kind, about, around::path_of(&facts))
        .argument("title", &letter.title)
        .argument("who", &who.name)
        .key(format!("{kind}-{}{}", letter.uid, date.unwrap_or_default()))
        .send(std::slice::from_ref(&letter.to))?;
    Ok(())
}

fn hand_over(letter: &Letter) -> Outcome<Option<Delivered>> {
    match &letter.what {
        What::Request { data, .. } => request(letter, data),
        What::Cancel { data } => cancel(letter, data),
        What::Reply { from, said } => reply(letter, from, said),
    }
}

fn worth_telling(letter: &Letter) -> Vec<Option<&Said>> {
    let said = match &letter.what {
        What::Request { is_quiet: true, .. } => return Vec::new(),
        What::Request { .. } | What::Cancel { .. } => return vec![None],
        What::Reply { said, .. } => said,
    };
    let is_news = |one: &&Said| !one.is_same || !one.word.is_empty();
    let news: Vec<&Said> = said.iter().filter(is_news).collect();
    let whole = news.iter().find(|one| one.date.is_none());
    whole.map_or_else(
        || news.iter().copied().map(Some).collect(),
        |one| vec![Some(*one)],
    )
}

pub fn deliver(letters: &[Letter]) -> Outcome<()> {
    if letters.is_empty() {
        return Ok(());
    }
    let who = me()?;
    for letter in letters {
        match store::whole(|| hand_over(letter)) {
            Ok(Some(delivered)) => {
                for said in worth_telling(letter) {
                    announce(letter, said, &delivered, &who)?;
                }
            }
            Ok(None) => {}
            Err(Fault::Platform(error)) => return Err(Fault::Platform(error)),
            Err(fault) => acloud::log::warn!("an invitation was not delivered: {fault:?}"),
        }
    }
    Ok(())
}
