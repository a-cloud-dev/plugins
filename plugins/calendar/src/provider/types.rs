use acloud::Timestamp;
use acloud::collections as platform;
use acloud::sharing::Grantee;

const EVENT: &str = "VEVENT";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Busy,
    View,
    Edit,
    Manage,
    Owner,
}

const ROLES: [(Role, platform::Role); 5] = [
    (Role::Busy, platform::Role::Busy),
    (Role::View, platform::Role::View),
    (Role::Edit, platform::Role::Edit),
    (Role::Manage, platform::Role::Manage),
    (Role::Owner, platform::Role::Owner),
];

impl Role {
    pub fn can_write(self) -> bool {
        self >= Self::Edit
    }

    pub(super) fn sent(self) -> platform::Role {
        ROLES
            .iter()
            .find(|(own, _)| *own == self)
            .map_or(platform::Role::Busy, |(_, sent)| *sent)
    }
}

impl From<platform::Role> for Role {
    fn from(sent: platform::Role) -> Self {
        ROLES
            .iter()
            .find(|(_, theirs)| *theirs == sent)
            .map_or(Self::Busy, |(own, _)| *own)
    }
}

#[derive(Clone, Debug)]
pub struct Details {
    pub name: String,
    pub description: String,
    pub color: String,
    pub timezone: String,
}

impl Details {
    pub(super) fn sent(self) -> platform::Details {
        platform::Details {
            name: self.name,
            description: self.description,
            color: self.color,
            timezone: self.timezone,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Calendar {
    pub id: String,
    pub details: Details,
    pub role: Role,
    pub owner: String,
    pub owner_name: String,
    pub is_default: bool,
}

impl From<platform::Collection> for Calendar {
    fn from(found: platform::Collection) -> Self {
        Self {
            id: found.id,
            details: Details {
                name: found.name,
                description: found.description,
                color: found.color,
                timezone: found.timezone,
            },
            role: found.role.into(),
            owner: found.owner,
            owner_name: found.owner_name,
            is_default: found.is_default,
        }
    }
}

pub(super) fn takes_events(found: &platform::Collection) -> bool {
    found.components.is_empty() || found.components.iter().any(|name| name == EVENT)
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

    pub(super) fn sent(&self) -> platform::Key {
        platform::Key::new(&self.calendar, &self.uid)
    }
}

impl From<platform::Key> for Key {
    fn from(key: platform::Key) -> Self {
        Self {
            calendar: key.collection,
            uid: key.uid,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Stored {
    pub key: Key,
    pub etag: String,
    pub data: String,
    pub is_event: bool,
    pub masked: bool,
}

impl Stored {
    pub(super) fn sent(&self) -> platform::Object {
        platform::Object {
            key: self.key.sent(),
            etag: self.etag.clone(),
            component: String::new(),
            data: String::new(),
            masked: self.masked,
        }
    }
}

impl From<platform::Object> for Stored {
    fn from(object: platform::Object) -> Self {
        Self {
            key: object.key.into(),
            etag: object.etag,
            is_event: object.component == EVENT,
            data: object.data,
            masked: object.masked,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Occurrence {
    pub key: Key,
    pub start: Timestamp,
    pub end: Timestamp,
}

#[derive(Clone, Debug)]
pub struct Span {
    pub events: Vec<Stored>,
    pub occurrences: Vec<Occurrence>,
    pub next: Option<String>,
}

impl From<platform::Span> for Span {
    fn from(span: platform::Span) -> Self {
        Self {
            events: span
                .objects
                .into_iter()
                .map(Stored::from)
                .filter(|object| object.is_event)
                .collect(),
            occurrences: span
                .occurrences
                .into_iter()
                .map(|taken| Occurrence {
                    key: taken.key.into(),
                    start: taken.start,
                    end: taken.end,
                })
                .collect(),
            next: span.next,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Share {
    pub id: String,
    pub grantee: Grantee,
    pub name: String,
    pub role: Role,
}

impl From<platform::Share> for Share {
    fn from(share: platform::Share) -> Self {
        Self {
            id: share.id,
            grantee: share.grantee,
            name: share.name,
            role: share.role.into(),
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
    pub(super) fn sent(self) -> platform::scheduling::Rsvp {
        match self {
            Self::Accepted => platform::scheduling::Rsvp::Accepted,
            Self::Tentative => platform::scheduling::Rsvp::Tentative,
            Self::Declined => platform::scheduling::Rsvp::Declined,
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
