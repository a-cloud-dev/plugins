use acloud::Timestamp;
use acloud::sharing::Grantee;

use crate::store::{self, Access};

pub use crate::store::Role;

const EVENT: &str = "VEVENT";

#[derive(Clone, Debug)]
pub struct Details {
    pub name: String,
    pub description: String,
    pub color: String,
    pub timezone: String,
}

impl From<Details> for store::Patch {
    fn from(details: Details) -> Self {
        Self {
            title: Some(details.name),
            description: Some(details.description),
            color: Some(details.color),
            timezone: Some(details.timezone),
        }
    }
}

pub struct Offer {
    pub calendar: Calendar,
    pub is_listed: bool,
}

#[derive(Clone, Debug)]
pub struct Calendar {
    pub id: String,
    pub details: Details,
    pub role: Role,
    pub owner: String,
    pub owner_name: String,
    pub is_default: bool,
    pub is_fed: bool,
    pub holds_events: bool,
}

impl Calendar {
    pub fn can_write(&self) -> bool {
        self.role.can_write() && !self.is_fed
    }

    pub(super) fn of(access: Access, owner_name: String) -> Self {
        let calendar = access.calendar;
        Self {
            id: calendar.id.to_string(),
            holds_events: calendar.components.0.iter().any(|held| held == "VEVENT"),
            is_default: access.role == Role::Owner && calendar.is_default(),
            details: Details {
                name: calendar.title,
                description: calendar.description,
                color: calendar.color,
                timezone: calendar.timezone,
            },
            role: access.role,
            is_fed: calendar.fed,
            owner: calendar.owner,
            owner_name,
        }
    }
}

pub(super) fn takes_events(access: &Access) -> bool {
    let components = &access.calendar.components.0;
    components.is_empty() || components.iter().any(|name| name == EVENT)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub calendar: String,
    pub uid: String,
}

impl Key {
    pub fn new(calendar: &str, uid: &str) -> Self {
        Self {
            calendar: calendar.to_owned(),
            uid: uid.to_owned(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Stored {
    pub id: acloud::Id,
    pub key: Key,
    pub etag: String,
    pub data: String,
    pub is_event: bool,
    pub masked: bool,
}

impl Stored {
    pub(super) fn of(role: Role, object: store::Object) -> Self {
        let head = object.head;
        Self {
            id: head.id,
            key: Key::new(&head.calendar.to_string(), &head.uid),
            etag: head.etag(),
            is_event: head.kind == EVENT,
            masked: role.sight(&head.class) == store::Sight::Masked,
            data: object.data,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Occurrence {
    pub key: Key,
    pub start: Timestamp,
    pub end: Timestamp,
}

#[derive(Clone, Debug, Default)]
pub struct Span {
    pub events: Vec<Stored>,
    pub occurrences: Vec<Occurrence>,
    pub next: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Share {
    pub id: String,
    pub grantee: Grantee,
    pub name: String,
    pub role: Role,
}

impl From<store::Share> for Share {
    fn from(share: store::Share) -> Self {
        Self {
            id: share.id.to_string(),
            grantee: share.grantee,
            name: share.name,
            role: share.role,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Reply {
    Accepted,
    Tentative,
    Declined,
}

impl Reply {
    pub fn read(word: &str) -> Option<Self> {
        let all = [Self::Accepted, Self::Tentative, Self::Declined];
        all.into_iter().find(|one| one.word() == word)
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Accepted => "ACCEPTED",
            Self::Tentative => "TENTATIVE",
            Self::Declined => "DECLINED",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Taken {
    pub start: Timestamp,
    pub end: Timestamp,
    pub tentative: bool,
}

#[derive(Clone, Debug)]
pub struct Free {
    pub person: String,
    pub visible: bool,
    pub taken: Vec<Taken>,
}

#[derive(Clone, Debug)]
pub struct Reminder {
    pub id: String,
    pub person: String,
    pub key: Key,
    pub title: String,
    pub start: Timestamp,
}
