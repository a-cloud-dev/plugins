mod admissions;
mod code;
mod rooms;

pub use code::{generate_code, is_code, parse_code};

use sqlx::PgPool;

pub const MAX_TITLE_CHARS: usize = 120;
pub const MAX_NAME_CHARS: usize = 60;
pub const MAX_PENDING_PER_ROOM: i64 = 50;
pub const PENDING_SECONDS: i64 = 15 * 60;
pub const ADMITTED_SECONDS: i64 = 12 * 60 * 60;
pub const ROOMS_LISTED: i64 = 50;

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct Room {
    pub id: i64,
    pub code: String,
    pub owner_id: i64,
    pub title: String,
    pub event_uid: Option<String>,
    pub lobby: bool,
    pub chat: bool,
    pub created_at: i64,
}

#[derive(Clone, Debug, Default)]
pub struct NewRoom {
    pub title: String,
    pub event_uid: Option<String>,
    pub lobby: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmissionStatus {
    Pending,
    Admitted,
    Denied,
    Expired,
}

impl AdmissionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Admitted => "admitted",
            Self::Denied => "denied",
            Self::Expired => "expired",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admission {
    pub id: i64,
    pub room_id: i64,
    pub name: String,
    pub status: AdmissionStatus,
    pub created_at: i64,
    pub expires_at: i64,
}

#[derive(Clone)]
pub struct Calls {
    db: PgPool,
    iam: crate::iam::Iam,
}

impl Calls {
    pub(crate) const fn new(db: PgPool, iam: crate::iam::Iam) -> Self {
        Self { db, iam }
    }
}
