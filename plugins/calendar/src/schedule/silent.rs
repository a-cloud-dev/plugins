use super::address::{People, attendees, key_of};
use super::read::{events, head, tree};
use crate::ical::tree::Node;
use crate::ical::{start_of, task};

const DECLINED: &str = "DECLINED";

fn is_at(event: &Node, start: i64) -> bool {
    event.get("RECURRENCE-ID").is_some() && start_of(event).is_ok_and(|at| at.instant() == start)
}

pub fn own_address(data: &str, person: &str) -> acloud::Result<String> {
    if !data.contains(DECLINED) || !data.contains("VALARM") {
        return Ok(String::new());
    }
    let Some(root) = tree(Some(data)) else {
        return Ok(String::new());
    };
    let people = People::named_in(&[Some(&root)])?;
    let own = events(&root)
        .flat_map(attendees)
        .find(|prop| people.is(person, &prop.value));
    Ok(own.and_then(|prop| key_of(&prop.value)).unwrap_or_default())
}

pub fn is_off(data: &str, own: &str, start: i64) -> bool {
    let Some(root) = tree(Some(data)) else {
        return true;
    };
    let moved = events(&root).find(|event| is_at(event, start));
    let Some(event) = moved.or_else(|| head(&root)) else {
        return task(data).is_none_or(|task| task.done_at.is_some());
    };
    let says = |found: Option<&str>, word: &str| {
        found.is_some_and(|found| found.eq_ignore_ascii_case(word))
    };
    let status = event.get("STATUS").map(|prop| prop.value.as_str());
    let me = attendees(event).find(|prop| key_of(&prop.value).is_some_and(|key| key == own));
    let answer = me.and_then(|prop| prop.param("PARTSTAT"));
    says(status, "CANCELLED") || says(answer, DECLINED)
}
