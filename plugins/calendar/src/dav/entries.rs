//! What a program is told about calendars, events and the scheduling boxes.

use acloud_dav::{CALDAV, Entry, Name, Value};

use crate::store::{Access, Head, LARGEST_EVENT, Received, Sight, shared_name};

const OC: &str = "http://owncloud.org/ns";
const CS: &str = "http://calendarserver.org/ns/";
pub const IC: &str = "http://apple.com/ns/ical/";

pub const COMPONENTS: Name = Name::new(CALDAV, "cal:supported-calendar-component-set");
pub const DESCRIPTION: Name = Name::new(CALDAV, "cal:calendar-description");
pub const TIMEZONE: Name = Name::new(CALDAV, "cal:calendar-timezone");
pub const DATA: Name = Name::new(CALDAV, "cal:calendar-data");
pub const MAX_RESOURCE_SIZE: Name = Name::new(CALDAV, "cal:max-resource-size");
pub const SHARING_MODES: Name = Name::new(CS, "cs:allowed-sharing-modes");
pub const COLOR: Name = Name::new(IC, "ic:calendar-color");
pub const OWNER_PRINCIPAL: Name = Name::new(OC, "oc:owner-principal");
pub const READ_ONLY: Name = Name::new(OC, "oc:read-only");
pub const INVITE: Name = Name::new(OC, "oc:invite");
pub const QUERY: Name = Name::new(CALDAV, "cal:calendar-query");
pub const MULTIGET: Name = Name::new(CALDAV, "cal:calendar-multiget");

const BOX_PRIVILEGES: &str = "<d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege><d:privilege><d:bind/></d:privilege><d:privilege><d:unbind/></d:privilege>";

pub fn home(account: &str) -> Entry {
    Entry::folder(account)
}

fn components(access: &Access) -> Value {
    let mut out = String::new();
    for name in &access.calendar.components.0 {
        out.push_str("<cal:comp name=\"");
        acloud_dav::xml::escape_into(&mut out, name);
        out.push_str("\"/>");
    }
    Value::Markup(out)
}

fn title(access: &Access, owner_name: &str) -> String {
    let title = &access.calendar.title;
    match access.owner_account {
        Some(_) => format!("{title} ({owner_name})"),
        None => title.clone(),
    }
}

fn texts(entry: Entry, access: &Access) -> Entry {
    let calendar = &access.calendar;
    let all = [
        (DESCRIPTION, &calendar.description),
        (COLOR, &calendar.color),
        (TIMEZONE, &calendar.timezone),
    ];
    all.into_iter()
        .filter(|(_, text)| !text.is_empty())
        .fold(entry, |entry, (name, text)| {
            entry.prop(name, Value::Text(text.clone()))
        })
}

fn sharing(entry: Entry, access: &Access) -> Entry {
    let Some(owner) = &access.owner_account else {
        let can_be_shared = Value::Markup("<cs:can-be-shared/>".to_owned());
        return entry.prop(SHARING_MODES, can_be_shared);
    };
    let read_only = i64::from(!access.can_write());
    entry
        .prop(OWNER_PRINCIPAL, Value::Text(acloud_dav::principal(owner)))
        .prop(READ_ONLY, Value::Number(read_only))
}

pub fn calendar(access: &Access, account: &str, owner_name: &str) -> Entry {
    let calendar = &access.calendar;
    let segment = match &access.owner_account {
        Some(owner) => shared_name(&calendar.name, owner),
        None => calendar.name.clone(),
    };
    let largest = i64::try_from(LARGEST_EVENT).unwrap_or(i64::MAX);
    let entry = Entry::folder(&title(access, owner_name))
        .named(&segment)
        .kind("<cal:calendar/>")
        .reports(&[QUERY, MULTIGET])
        .synced(&calendar.seq.to_string())
        .writable(access.can_write())
        .owner(access.owner_account.as_deref().unwrap_or(account))
        .prop(COMPONENTS, components(access))
        .prop(MAX_RESOURCE_SIZE, Value::Number(largest));
    sharing(texts(entry, access), access)
}

pub fn content_type(kind: &str) -> String {
    let kind = kind.to_lowercase();
    format!("text/calendar; charset=utf-8; component={kind}")
}

pub fn event(head: &Head) -> Entry {
    let size = u64::try_from(head.size).unwrap_or_default();
    Entry::file(&head.name, &head.etag(), &content_type(&head.kind), size).modified(head.changed)
}

/// Whether the size of an event is only known from the text the person is
/// shown.
pub fn is_masked(access: &Access, head: &Head) -> bool {
    access.role.sight(&head.class) == Sight::Masked
}

pub fn scheduling_box(name: &str, title: &str) -> Entry {
    let privileges = Value::Markup(BOX_PRIVILEGES.to_owned());
    Entry::folder(title)
        .named(name)
        .kind(&format!("<cal:schedule-{name}/>"))
        .prop(acloud_dav::names::PRIVILEGES, privileges)
}

pub fn letter_type(letter: &Received) -> String {
    format!("text/calendar; charset=utf-8; method={}", letter.method)
}

pub fn letter(letter: &Received) -> Entry {
    let size = u64::try_from(letter.size).unwrap_or_default();
    Entry::file(
        &letter.name,
        &letter.id.to_string(),
        &letter_type(letter),
        size,
    )
    .modified(letter.at)
    .later(DATA)
}
