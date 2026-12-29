use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{Desk, Told, keeping};
use crate::matrix::house::{Device, File, Keeping, Kept, People, Person, Session, Signed, Status};
use crate::matrix::wire::{Answered, Carried, Refusal};
use crate::messenger::ledger;
use crate::{frame, people};

const LARGEST: u64 = 20 * 1024 * 1024;
const IN_MEMORY: u64 = 1024 * 1024;

fn later() -> Refusal {
    Refusal::forbidden("Passwords for programs are kept in your account settings")
}

impl Desk {
    fn lane(&self, lane: &str) -> String {
        match lane {
            "" => self.device.clone(),
            lane => format!("{}/{lane}", self.device),
        }
    }

    pub fn seated(&self, room: &str) -> Answered<()> {
        crate::messenger::seated(&self.caller, room)
            .map_err(|_| Refusal::forbidden("You are not in this room"))
    }

    pub fn blob(&self, id: &str) -> Answered<Blob> {
        let may_read = match keeping::bearer(id).told()? {
            Some((person, _)) if person == self.caller.id => true,
            Some((person, true)) => {
                let near = ledger::reachable(&self.caller, &[person]).told()?;
                !near.is_empty()
            }
            Some(_) => false,
            None => ledger::may_read(&self.caller, id).told()?,
        };
        if !may_read {
            return Err(Refusal::missing("Unknown file"));
        }
        acloud::blobs::get(id).told()
    }
}

impl People for Desk {
    fn server(&self) -> String {
        self.server.clone()
    }

    fn address(&self) -> String {
        self.address.clone()
    }

    fn session(&self) -> Option<Session> {
        Some(Session {
            person: Person {
                id: self.caller.id.clone(),
                name: self.caller.name.clone(),
            },
            device: self.device.clone(),
        })
    }

    fn sign_in(&self, _name: &str, _password: &str, _device: (&str, &str)) -> Answered<Signed> {
        Err(later())
    }

    fn sign_out(&self, _everywhere: bool) -> Answered<()> {
        Err(later())
    }

    fn devices(&self) -> Answered<Vec<Device>> {
        Ok(vec![Device {
            id: self.device.clone(),
            name: String::new(),
            seen: Timestamp::now().unix_micros() / 1000,
        }])
    }

    fn person(&self, person: &str) -> Answered<Option<Person>> {
        let found = acloud::people(&[person.to_owned()]).told()?;
        Ok(found.into_iter().next().map(|one| Person {
            id: one.id,
            name: one.name,
        }))
    }

    fn people(&self, words: &str, limit: u32) -> Answered<Vec<Person>> {
        let found = people::find(&self.caller, words).told()?;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let shown = found.into_iter().take(limit);
        Ok(shown
            .map(|one| Person {
                id: one.id,
                name: one.name,
            })
            .collect())
    }

    fn status(&self, person: &str) -> Answered<Status> {
        let mut known = frame::statuses(&[person.to_owned()]).told()?;
        let status = known.remove(person).unwrap_or_default();
        let presence = match status.presence.as_str() {
            "available" => "online",
            "offline" => "offline",
            _ => "unavailable",
        };
        Ok(Status {
            presence: presence.to_owned(),
            words: status.words,
        })
    }

    fn set_status(&self, status: &Status) -> Answered<()> {
        let presence = match status.presence.as_str() {
            "online" => "available",
            "offline" => "offline",
            _ => "away",
        };
        people::set_presence(&self.caller, presence).told()
    }
}

impl Keeping for Desk {
    fn kept(&self, room: Option<&str>, kind: &str) -> Answered<Option<Value>> {
        keeping::kept(&self.caller.id, room.unwrap_or_default(), kind).told()
    }

    fn keep(&self, room: Option<&str>, kind: &str, value: &Value) -> Answered<()> {
        if let Some(room) = room {
            self.seated(room)?;
        }
        keeping::keep(&self.caller.id, room.unwrap_or_default(), kind, value).told()
    }

    fn kept_since(&self, revision: i64) -> Answered<(i64, Vec<Kept>)> {
        let (last, found) = keeping::since(&self.caller.id, revision).told()?;
        let kept = found.into_iter().map(|one| Kept {
            room: Some(one.room).filter(|room| !room.is_empty()),
            kind: one.kind,
            value: one.value,
        });
        Ok((last, kept.collect()))
    }

    fn recall(&self, lane: &str, mark: &str) -> Answered<Option<Value>> {
        let number = mark.strip_prefix('n').and_then(|text| text.parse().ok());
        let Some(number) = number else {
            return Ok(None);
        };
        keeping::recall(&self.caller.id, &self.lane(lane), number).told()
    }

    fn note(&self, lane: &str, marks: &Value) -> Answered<String> {
        let number = keeping::note(&self.caller.id, &self.lane(lane), marks).told()?;
        Ok(format!("n{number}"))
    }

    fn store(&self, name: &str, media_type: &str, body: &Carried) -> Answered<String> {
        let name = if name.is_empty() { "file" } else { name };
        if matches!(body, Carried::Bytes(bytes) if bytes.len() as u64 > LARGEST) {
            return Err(Refusal::new(413, "M_TOO_LARGE", "The file is too large"));
        }
        let blob = match body {
            Carried::Bytes(bytes) => acloud::blobs::store(name, media_type, bytes),
            Carried::Stored(id) => acloud::blobs::get(id),
        };
        let blob = blob.told()?;
        keeping::bring(&self.caller.id, &blob).told()?;
        Ok(blob.id)
    }

    fn file(&self, id: &str) -> Answered<(File, Carried)> {
        let blob = self.blob(id)?;
        let body = if blob.size > IN_MEMORY {
            Carried::Stored(blob.id.clone())
        } else {
            Carried::Bytes(blob.bytes().told()?)
        };
        let file = File {
            id: blob.id,
            name: blob.name,
            media_type: blob.media_type,
            size: blob.size,
        };
        Ok((file, body))
    }

    fn largest(&self) -> u64 {
        LARGEST
    }
}
