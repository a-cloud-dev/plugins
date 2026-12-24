use std::cell::RefCell;

use acloud::serde_json::Value;
use chat::matrix::house::{
    Device, File, Keeping, Kept, Page, People, Person, Relation, Room, Said, Session, Signed, Span,
    Standing, Status, What,
};
use chat::matrix::wire::{Answered, Carried, Refusal};

use crate::city::{City, Hall, Keepsake, PASSWORD, Pass, SERVER, name_of, person};

pub struct Desk<'a> {
    pub city: &'a RefCell<City>,
    pub token: String,
}

impl Desk<'_> {
    pub fn me(&self) -> String {
        self.session()
            .map(|session| session.person.id)
            .unwrap_or_default()
    }

    pub fn key(&self, transaction: &str) -> String {
        format!("{} {transaction}", self.token)
    }

    pub fn written(
        &self,
        room: &str,
        what: What,
        transaction: &str,
        fill: impl Fn(&mut Said),
    ) -> Answered<String> {
        let (me, key) = (self.me(), self.key(transaction));
        let mut city = self.city.borrow_mut();
        if let Some(event) = city.transactions.get(&key) {
            return Ok(event.clone());
        }
        let is_inside = city
            .hall(room, &me)?
            .seats
            .get(&me)
            .is_some_and(|seat| seat.standing == Some(Standing::Joined));
        if !is_inside {
            return Err(Refusal::forbidden("You are not in this room"));
        }
        let event = city.say(room, &me, what).event;
        if let Some(last) = city.hall_mut(room, &me)?.said.last_mut() {
            last.transaction = Some(key.clone());
            fill(last);
        }
        Ok(city.once(key, &event))
    }

    pub fn shown(&self, mut said: Said) -> Said {
        said.transaction = said.transaction.and_then(|key| {
            key.strip_prefix(&format!("{} ", self.token))
                .map(str::to_owned)
        });
        said
    }

    pub fn cut(&self, room: &str, span: Span, wanted: impl Fn(&Said) -> bool) -> Answered<Page> {
        let (me, city) = (self.me(), self.city.borrow());
        let hall = city.hall(room, &me)?;
        let since = hall.seats.get(&me).map_or(0, |seat| seat.since);
        let from = span
            .from
            .unwrap_or(if span.backward { i64::MAX } else { 0 });
        let mut found: Vec<Said> = hall
            .said
            .iter()
            .filter(|said| said.position >= since && wanted(said))
            .filter(|said| (said.position < from) == span.backward)
            .cloned()
            .map(|said| self.shown(said))
            .collect();
        if span.backward {
            found.reverse();
        }
        let limit = usize::try_from(span.limit).unwrap_or(usize::MAX);
        let more = found.len() > limit;
        found.truncate(limit);
        Ok(Page { said: found, more })
    }
}

pub fn about(what: &What) -> Option<(&str, Relation)> {
    match what {
        What::Edit { about, .. } => Some((about, Relation::Edit)),
        What::Reaction { about, .. } => Some((about, Relation::Reaction)),
        _ => None,
    }
}

pub fn summary(id: &str, hall: &Hall, me: &str) -> Option<Room> {
    let seat = hall.seats.get(me)?;
    let last = i64::try_from(hall.said.len()).unwrap_or_default();
    let unread = |said: &&Said| {
        let is_text = matches!(said.what, What::Text { .. } | What::File { .. });
        said.position > seat.read && said.person != me && is_text
    };
    let count = |found: usize| u32::try_from(found).unwrap_or_default();
    Some(Room {
        id: id.to_owned(),
        name: hall.name.clone(),
        topic: hall.topic.clone(),
        direct: hall.direct,
        sealed: hall.sealed,
        past: hall.past,
        led: false,
        made_by: hall.made_by.clone(),
        made_at: hall.made_at,
        standing: seat.standing?,
        last,
        heard: hall.said.last().map_or(hall.made_at, |said| said.at),
        read: hall.seats.values().map(|seat| seat.read).sum(),
        unread: count(hall.said.iter().filter(unread).count()),
        mentions: count(
            hall.said
                .iter()
                .filter(unread)
                .filter(|said| said.mentions.iter().any(|one| one == me))
                .count(),
        ),
        typing: hall.typing.clone(),
        notify: seat.notify,
    })
}

impl People for Desk<'_> {
    fn server(&self) -> String {
        SERVER.to_owned()
    }

    fn address(&self) -> String {
        format!("https://{SERVER}")
    }

    fn session(&self) -> Option<Session> {
        let city = self.city.borrow();
        let pass = city.passes.get(&self.token)?;
        Some(Session {
            person: person(&pass.person),
            device: pass.device.clone(),
        })
    }

    fn sign_in(&self, name: &str, password: &str, device: (&str, &str)) -> Answered<Signed> {
        let id = match name {
            "ada" => "1",
            "ben" => "2",
            "cleo" => "3",
            other => other,
        };
        if password != PASSWORD || name_of(id).is_none() {
            return Err(Refusal::forbidden("Wrong name or password"));
        }
        let mut city = self.city.borrow_mut();
        let token = city.id("token");
        let device_id = if device.0.is_empty() {
            city.id("DEVICE")
        } else {
            device.0.to_owned()
        };
        let pass = Pass {
            person: id.to_owned(),
            device: device_id.clone(),
            name: device.1.to_owned(),
        };
        city.passes.insert(token.clone(), pass);
        Ok(Signed {
            session: Session {
                person: person(id),
                device: device_id,
            },
            token,
        })
    }

    fn sign_out(&self, everywhere: bool) -> Answered<()> {
        let me = self.me();
        self.city
            .borrow_mut()
            .passes
            .retain(|token, pass| !(token == &self.token || everywhere && pass.person == me));
        Ok(())
    }

    fn devices(&self) -> Answered<Vec<Device>> {
        let me = self.me();
        let city = self.city.borrow();
        let own = city.passes.values().filter(|pass| pass.person == me);
        Ok(own
            .map(|pass| Device {
                id: pass.device.clone(),
                name: pass.name.clone(),
                seen: 1_790_000_000_000,
            })
            .collect())
    }

    fn person(&self, id: &str) -> Answered<Option<Person>> {
        Ok(name_of(id).map(|_| person(id)))
    }

    fn people(&self, words: &str, limit: u32) -> Answered<Vec<Person>> {
        let words = words.to_lowercase();
        Ok(["1", "2", "3"]
            .into_iter()
            .map(person)
            .filter(|one| one.name.to_lowercase().contains(&words))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .collect())
    }

    fn status(&self, id: &str) -> Answered<Status> {
        let city = self.city.borrow();
        let known = city.status.get(id).cloned();
        let (presence, words) = known.unwrap_or(("offline".to_owned(), String::new()));
        Ok(Status { presence, words })
    }

    fn set_status(&self, status: &Status) -> Answered<()> {
        let told = (status.presence.clone(), status.words.clone());
        self.city.borrow_mut().status.insert(self.me(), told);
        Ok(())
    }
}

impl Keeping for Desk<'_> {
    fn kept(&self, room: Option<&str>, kind: &str) -> Answered<Option<Value>> {
        let (me, city) = (self.me(), self.city.borrow());
        Ok(city
            .keepsakes
            .iter()
            .find(|one| {
                one.person == me && one.kept.kind == kind && one.kept.room.as_deref() == room
            })
            .map(|one| one.kept.value.clone()))
    }

    fn keep(&self, room: Option<&str>, kind: &str, value: &Value) -> Answered<()> {
        let person = self.me();
        let mut city = self.city.borrow_mut();
        let revision = city.tick();
        city.keepsakes.retain(|one| {
            one.person != person || one.kept.kind != kind || one.kept.room.as_deref() != room
        });
        let kept = Kept {
            room: room.map(str::to_owned),
            kind: kind.to_owned(),
            value: value.clone(),
        };
        city.keepsakes.push(Keepsake {
            person,
            revision,
            kept,
        });
        Ok(())
    }

    fn kept_since(&self, revision: i64) -> Answered<(i64, Vec<Kept>)> {
        let (me, city) = (self.me(), self.city.borrow());
        let own = || city.keepsakes.iter().filter(|one| one.person == me);
        let last = own().map(|one| one.revision).max().unwrap_or(revision);
        let fresh = own()
            .filter(|one| one.revision > revision)
            .map(|one| Kept {
                room: one.kept.room.clone(),
                kind: one.kept.kind.clone(),
                value: one.kept.value.clone(),
            })
            .collect();
        Ok((last, fresh))
    }

    fn recall(&self, _lane: &str, mark: &str) -> Answered<Option<Value>> {
        let number = mark.strip_prefix('n').and_then(|text| text.parse().ok());
        let city = self.city.borrow();
        Ok(number.and_then(|number: usize| city.notes.get(number).cloned()))
    }

    fn note(&self, _lane: &str, marks: &Value) -> Answered<String> {
        let notes = &mut self.city.borrow_mut().notes;
        notes.push(marks.clone());
        Ok(format!("n{}", notes.len() - 1))
    }

    fn store(&self, name: &str, media_type: &str, body: &Carried) -> Answered<String> {
        Ok(self.city.borrow_mut().deposit(name, media_type, body))
    }

    fn file(&self, id: &str) -> Answered<(File, Carried)> {
        let city = self.city.borrow();
        let found = city.files.get(id);
        let kept = found.ok_or_else(|| Refusal::missing("Unknown file"))?;
        let file = File {
            id: id.to_owned(),
            name: kept.name.clone(),
            media_type: kept.media_type.clone(),
            size: u64::try_from(kept.bytes.len()).unwrap_or_default(),
        };
        Ok((file, Carried::Bytes(kept.bytes.clone())))
    }

    fn largest(&self) -> u64 {
        256 * 1024 * 1024
    }
}
