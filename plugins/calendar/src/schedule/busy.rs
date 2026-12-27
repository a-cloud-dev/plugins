use super::address::People;
use super::read::{head, tree};
use crate::ical::tree::{Node, Prop};
use crate::store::{self, Fault, Outcome};

const LONGEST: i64 = 427 * 86_400;
const MOST_PEOPLE: usize = 50;
const MOST_SPANS: usize = 2_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub start: i64,
    pub end: i64,
    pub is_tentative: bool,
}

pub struct Except {
    pub uid: String,
    pub start: i64,
}

pub struct Busy {
    pub person: String,
    pub is_visible: bool,
    pub taken: Vec<Taken>,
}

fn upper(prop: Option<&Prop>) -> String {
    prop.map(|prop| prop.value.to_ascii_uppercase())
        .unwrap_or_default()
}

fn tentative(event: &Node, person: &str, people: &People) -> Option<bool> {
    let status = upper(event.get("STATUS"));
    if upper(event.get("TRANSP")) == "TRANSPARENT" || status == "CANCELLED" {
        return None;
    }
    let own = event
        .all("ATTENDEE")
        .find(|prop| people.is(person, &prop.value));
    let answer = own.map(|prop| {
        prop.param("PARTSTAT")
            .unwrap_or("NEEDS-ACTION")
            .to_ascii_uppercase()
    });
    match answer.as_deref() {
        Some("DECLINED") => None,
        Some("TENTATIVE" | "NEEDS-ACTION") => Some(true),
        _ => Some(status == "TENTATIVE"),
    }
}

fn merged(mut taken: Vec<Taken>) -> Vec<Taken> {
    taken.sort_by_key(|span| (span.start, span.end));
    let mut found: Vec<Taken> = Vec::new();
    for next in taken {
        match found.last_mut() {
            Some(last) if next.start <= last.end && next.is_tentative == last.is_tentative => {
                last.end = last.end.max(next.end);
            }
            _ => found.push(next),
        }
    }
    found.truncate(MOST_SPANS);
    found
}

fn busy_of(person: &str, (from, to): (i64, i64), except: Option<&Except>) -> Outcome<Busy> {
    let mut calendars = store::open_to_me(person)?;
    calendars.retain(|access| !access.calendar.fed);
    let mut trees = Vec::new();
    for access in &calendars {
        let heads = store::in_range(access, Some("VEVENT"), from, to)?;
        let objects = store::texts(access, heads)?;
        trees.extend(objects.into_iter().filter_map(|object| {
            let root = tree(Some(&object.data))?;
            Some((root, object))
        }));
    }
    let roots: Vec<Option<&Node>> = trees.iter().map(|(root, _)| Some(root)).collect();
    let people = People::named_in(&roots)?;
    let mut taken = Vec::new();
    for (root, object) in &trees {
        let Some(is_tentative) = head(root).and_then(|event| tentative(event, person, &people))
        else {
            continue;
        };
        let is_counted =
            |start: i64| except.is_none_or(|one| one.uid != object.head.uid || one.start != start);
        let spans = store::between(object, from, to).into_iter();
        taken.extend(
            spans
                .filter(|(start, _)| is_counted(*start))
                .map(|(start, end)| Taken {
                    start,
                    end,
                    is_tentative,
                }),
        );
    }
    Ok(Busy {
        person: person.to_owned(),
        is_visible: !calendars.is_empty(),
        taken: merged(taken),
    })
}

pub fn busy(
    people: &[&str],
    (from, to): (i64, i64),
    except: Option<&Except>,
) -> Outcome<Vec<Busy>> {
    if from >= to || to - from > LONGEST || people.len() > MOST_PEOPLE {
        let reason = "ask for at most 14 months and 50 people at a time";
        return Err(Fault::Invalid(reason.to_owned()));
    }
    people
        .iter()
        .map(|person| busy_of(person, (from, to), except))
        .collect()
}
