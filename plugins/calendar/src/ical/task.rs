use acloud::{Error, Result};
use chrono::{NaiveDate, TimeDelta};
use serde::{Deserialize, Serialize};

use super::checks::{check_rules, check_text, check_zone};
use super::model::RecurrenceRule;
use super::read::start_of;
use super::series::{current_rules, set_rules};
use super::spans::Series;
use super::time::{When, format_local, format_utc, local_of, parse_local, parse_utc};
use super::tree::{Item, Node, Prop, escape, parse};
use super::{feed, finish, scope};

const TASK: &str = "VTODO";
const STARTS: &str = "DTSTART";
const DUE: &str = "DUE";
const DONE_AT: &str = "COMPLETED";
const ORDER: &str = "X-APPLE-SORT-ORDER";
const ABOUT: &str = "X-ACLOUD-ABOUT";
const RELATED: &str = "RELATED-TO";
const PRIORITY: &str = "PRIORITY";
const HIGH: std::ops::RangeInclusive<u8> = 1..=4;
const APPLE_EPOCH: i64 = 978_307_200;
const DAY: i64 = 86_400;
const FAR: i64 = 40 * 366 * DAY;
const LOOKED_AHEAD: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Due {
    pub at: String,
    pub time_zone: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    pub title: String,
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub title: String,
    pub text: String,
    pub due: Option<Due>,
    pub rules: Vec<RecurrenceRule>,
    pub done_at: Option<i64>,
    pub is_starred: bool,
    pub order: i64,
    pub parent: Option<String>,
    pub about: Option<About>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Wish {
    pub title: Option<String>,
    pub text: Option<String>,
    #[serde(deserialize_with = "present")]
    pub due: Option<Option<Due>>,
    pub rules: Option<Vec<RecurrenceRule>>,
    pub is_done: Option<bool>,
    pub is_starred: Option<bool>,
    #[serde(skip)]
    pub order: Option<i64>,
    #[serde(skip)]
    pub parent: Option<Option<String>>,
    #[serde(skip)]
    pub about: Option<About>,
}

fn present<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<Option<Due>>, D::Error> {
    Option::deserialize(from).map(Some)
}

impl Due {
    fn when(&self) -> Result<When> {
        check_zone(self.time_zone.as_deref())?;
        if let Ok(date) = NaiveDate::parse_from_str(&self.at, "%Y-%m-%d") {
            return Ok(When::Date(date));
        }
        let local = parse_local(&self.at)?;
        Ok(When::build(local, self.time_zone.as_deref(), false))
    }

    fn of(when: &When) -> Self {
        Self {
            at: match when {
                When::Date(date) => date.format("%Y-%m-%d").to_string(),
                other => format_local(other.local()),
            },
            time_zone: when.zone_name(),
        }
    }
}

fn is_main(node: &Node) -> bool {
    node.name == TASK && node.get("RECURRENCE-ID").is_none()
}

fn due_of(node: &Node) -> Option<When> {
    let prop = node.get(DUE).or_else(|| node.get(STARTS))?;
    When::parse(prop).ok()
}

fn is_done(node: &Node) -> bool {
    let status = node.get("STATUS").map(|prop| prop.value.trim());
    let is_closed = status.is_some_and(|status| {
        status.eq_ignore_ascii_case("COMPLETED") || status.eq_ignore_ascii_case("CANCELLED")
    });
    is_closed || node.get(DONE_AT).is_some()
}

fn done_at(node: &Node) -> Option<i64> {
    let said = [DONE_AT, "LAST-MODIFIED"]
        .iter()
        .find_map(|name| parse_utc(node.get(name)?.value.trim()));
    is_done(node).then(|| said.unwrap_or_default())
}

fn is_starred(node: &Node) -> bool {
    let said = node.get(PRIORITY).map(|prop| prop.value.trim().parse());
    matches!(said, Some(Ok(priority)) if HIGH.contains(&priority))
}

fn order_of(node: &Node) -> i64 {
    let said = node
        .get(ORDER)
        .and_then(|prop| prop.value.trim().parse().ok());
    let made = || {
        let at = parse_utc(node.get("CREATED")?.value.trim())?;
        Some(at - APPLE_EPOCH)
    };
    said.or_else(made).unwrap_or_default()
}

fn is_parent_link(prop: &Prop) -> bool {
    let kind = prop.param("RELTYPE");
    prop.name == RELATED && kind.is_none_or(|kind| kind.eq_ignore_ascii_case("PARENT"))
}

fn parent_of(node: &Node) -> Option<String> {
    let link = node.props().find(|prop| is_parent_link(prop))?;
    Some(link.value.clone()).filter(|uid| !uid.is_empty())
}

fn about_of(node: &Node) -> Option<About> {
    let prop = node.get(ABOUT)?;
    let to = prop.value.trim().to_owned();
    let title = prop.param("X-TITLE")?.to_owned();
    to.starts_with(crate::begin::APPS)
        .then_some(About { title, to })
}

fn read(node: &Node) -> Task {
    Task {
        title: node.text("SUMMARY").unwrap_or_default(),
        text: node.text("DESCRIPTION").unwrap_or_default(),
        due: due_of(node).map(|when| Due::of(&when)),
        rules: node
            .get(STARTS)
            .and_then(|_| current_rules(node).ok())
            .unwrap_or_default(),
        done_at: done_at(node),
        is_starred: is_starred(node),
        order: order_of(node),
        parent: parent_of(node),
        about: about_of(node),
    }
}

pub fn task(data: &str) -> Option<Task> {
    parse(data)
        .ok()?
        .nodes()
        .find(|node| is_main(node))
        .map(read)
}

fn lead_of(node: &Node) -> TimeDelta {
    let start = node.get(STARTS).and_then(|prop| When::parse(prop).ok());
    let due = node.get(DUE).and_then(|prop| When::parse(prop).ok());
    let lead = due
        .zip(start)
        .map(|(due, start)| due.local() - start.local());
    lead.unwrap_or_default().max(TimeDelta::zero())
}

fn put_due(node: &mut Node, when: &When) {
    let start = when.with_local(when.local() - lead_of(node));
    node.remove("DURATION");
    node.replace(start.prop(STARTS));
    node.replace(when.prop(DUE));
}

fn ring_at_due(node: &mut Node) {
    let has_time = due_of(node).is_some_and(|when| !when.is_date());
    let alarms = node.nodes().filter(|child| child.name == "VALARM").count();
    if !has_time || alarms > 0 {
        return;
    }
    let mut alarm = Node::new("VALARM");
    alarm.push(Prop::new("ACTION", &[], "DISPLAY"));
    alarm.push(Prop::new("DESCRIPTION", &[], "Reminder"));
    alarm.push(Prop::new("TRIGGER", &[], "PT0S"));
    node.items.push(Item::Node(alarm));
}

fn close(node: &mut Node, now: i64) {
    node.replace(Prop::new("STATUS", &[], "COMPLETED"));
    node.replace(Prop::new("PERCENT-COMPLETE", &[], "100"));
    node.replace(Prop::new(DONE_AT, &[], &format_utc(now)));
}

fn open(node: &mut Node) {
    node.replace(Prop::new("STATUS", &[], "NEEDS-ACTION"));
    node.remove("PERCENT-COMPLETE");
    node.remove(DONE_AT);
}

fn next_due(root: &Node, now: i64) -> Option<When> {
    let node = root.nodes().find(|node| is_main(node))?;
    let start = start_of(node).ok()?;
    let after = start.instant().max(now - DAY);
    let series = Series::of(root, TASK).ok()?;
    let found = series.between((after + 1, after + FAR), LOOKED_AHEAD);
    let next = found.into_iter().find(|(start, _)| *start > after)?.0;
    let next = local_of(start.zone_name().as_deref(), next);
    Some(due_of(node)?.with_local(next + lead_of(node)))
}

fn used_up(rules: &mut [RecurrenceRule]) {
    for count in rules.iter_mut().filter_map(|rule| rule.count.as_mut()) {
        *count = count.saturating_sub(1).max(1);
    }
}

fn finish_one(root: &mut Node, now: i64) -> Result<()> {
    let next = next_due(root, now);
    let node = main(root)?;
    let Some(next) = next else {
        close(node, now);
        return Ok(());
    };
    let mut rules = current_rules(node)?;
    used_up(&mut rules);
    put_due(node, &next);
    set_rules(node, &rules)
}

fn main(root: &mut Node) -> Result<&mut Node> {
    let mut nodes = root.nodes_mut();
    nodes
        .find(|node| is_main(node))
        .ok_or_else(Error::not_found)
}

fn write(node: &mut Node, wish: &Wish) -> Result<()> {
    if let Some(title) = &wish.title {
        check_text("title", title)?;
        node.replace(Prop::new("SUMMARY", &[], &escape(title)));
    }
    if let Some(text) = &wish.text {
        check_text("text", text)?;
        node.remove("DESCRIPTION");
        if !text.is_empty() {
            node.push(Prop::new("DESCRIPTION", &[], &escape(text)));
        }
    }
    match &wish.due {
        Some(Some(due)) => {
            let rules = current_rules(node).unwrap_or_default();
            put_due(node, &due.when()?);
            set_rules(node, &rules)?;
            ring_at_due(node);
        }
        Some(None) => [DUE, STARTS, "RRULE", "DURATION"]
            .iter()
            .for_each(|name| node.remove(name)),
        None => {}
    }
    write_place(node, wish);
    if let Some(About { title, to }) = &wish.about {
        let title = title.replace(['"', '\r', '\n'], " ");
        node.replace(Prop::new(ABOUT, &[], to).with_param("X-TITLE", &title));
    }
    if let Some(rules) = &wish.rules {
        check_rules(rules)?;
        node.remove("RRULE");
        if node.get(STARTS).is_some() {
            set_rules(node, rules)?;
        }
    }
    Ok(())
}

fn write_place(node: &mut Node, wish: &Wish) {
    match wish.is_starred {
        Some(true) => node.replace(Prop::new(PRIORITY, &[], "1")),
        Some(false) if is_starred(node) => node.remove(PRIORITY),
        _ => {}
    }
    if let Some(order) = wish.order {
        node.replace(Prop::new(ORDER, &[], &order.to_string()));
    }
    if let Some(parent) = &wish.parent {
        node.retain_props(|prop| !is_parent_link(prop));
        if let Some(parent) = parent {
            node.push(Prop::new(RELATED, &[], parent));
        }
    }
}

pub fn first_order(now: i64) -> i64 {
    APPLE_EPOCH - now
}

pub fn new_task(uid: &str, wish: &Wish, now: i64) -> Result<String> {
    let mut node = Node::new(TASK);
    node.push(Prop::new("UID", &[], uid));
    node.push(Prop::new("SUMMARY", &[], ""));
    open(&mut node);
    let mut root = feed::calendar_node();
    root.items.push(Item::Node(node));
    changed(root, wish, now)
}

pub fn changed_task(data: &str, wish: &Wish, now: i64) -> Result<String> {
    changed(super::parsed(data)?, wish, now)
}

fn changed(mut root: Node, wish: &Wish, now: i64) -> Result<String> {
    write(main(&mut root)?, wish)?;
    match wish.is_done {
        Some(true) if !is_done(main(&mut root)?) => finish_one(&mut root, now)?,
        Some(false) => open(main(&mut root)?),
        _ => {}
    }
    scope::stamp(main(&mut root)?, local_of(None, now));
    Ok(finish::finish(root))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_803_978_000;

    fn wish(at: &str, rule: &str) -> Wish {
        let rules = acloud::serde_json::from_str(&format!("[{rule}]"));
        Wish {
            title: Some("Water the plants".to_owned()),
            due: Some(Some(Due {
                at: at.to_owned(),
                time_zone: Some("Europe/Berlin".to_owned()),
            })),
            rules: rules.ok(),
            ..Wish::default()
        }
    }

    fn done() -> Wish {
        Wish {
            is_done: Some(true),
            ..Wish::default()
        }
    }

    fn due(data: &str) -> Option<String> {
        task(data)?.due.map(|due| due.at)
    }

    #[test]
    fn a_task_is_written_read_closed_and_opened_again() {
        let data = new_task("t", &wish("2027-03-02T09:00:00", ""), NOW).unwrap();
        assert!(data.contains("TRIGGER:PT0S"));
        assert!(data.find("BEGIN:VTIMEZONE") < data.find("BEGIN:VTODO"));
        assert_eq!(due(&data).as_deref(), Some("2027-03-02T09:00:00"));
        let closed = changed_task(&data, &done(), NOW).unwrap();
        assert_eq!(task(&closed).unwrap().done_at, Some(NOW));
        let again = Wish {
            is_done: Some(false),
            ..Wish::default()
        };
        let opened = changed_task(&closed, &again, NOW).unwrap();
        assert_eq!(task(&opened), task(&data));
    }

    #[test]
    fn a_repeating_task_goes_on_to_its_next_date_until_none_is_left() {
        let rule = r#"{"frequency": "weekly", "count": 2}"#;
        let data = new_task("t", &wish("2027-03-02", rule), NOW).unwrap();
        let next = changed_task(&data, &done(), NOW).unwrap();
        assert_eq!(due(&next).as_deref(), Some("2027-03-09"));
        assert_eq!(task(&next).unwrap().done_at, None);
        let last = changed_task(&next, &done(), NOW).unwrap();
        assert!(task(&last).unwrap().done_at.is_some());
    }

    #[test]
    fn a_daily_task_left_for_weeks_goes_on_from_today() {
        let rule = r#"{"frequency": "daily"}"#;
        let data = new_task("t", &wish("2027-01-02T09:00:00", rule), NOW).unwrap();
        let next = changed_task(&data, &done(), NOW).unwrap();
        assert_eq!(due(&next).as_deref(), Some("2027-03-02T09:00:00"));
    }

    #[test]
    fn the_days_between_start_and_due_stay() {
        let data = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:x\r\nDTSTART;VALUE=DATE:20270301\r\nDUE;VALUE=DATE:20270303\r\nRRULE:FREQ=WEEKLY\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        let next = changed_task(data, &done(), NOW).unwrap();
        assert!(next.contains("DTSTART;VALUE=DATE:20270308"));
        assert_eq!(due(&next).as_deref(), Some("2027-03-10"));
    }

    #[test]
    fn a_task_of_a_phone_with_only_a_due_date_is_read() {
        let data = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:x\r\nSUMMARY:Bread\r\nDUE;VALUE=DATE:20270302\r\nRRULE:FREQ=DAILY\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        let found = task(data).unwrap();
        assert_eq!(found.due.unwrap().at, "2027-03-02");
        assert!(found.rules.is_empty());
        let gone = Wish {
            due: Some(None),
            ..Wish::default()
        };
        let free = changed_task(data, &gone, NOW).unwrap();
        assert_eq!(task(&free).unwrap().due, None);
    }
}
