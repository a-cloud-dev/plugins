use acloud::prelude::*;

use super::log::said;
use super::{Desk, Told};
use crate::matrix::house::{Halls, Member, Notify, Person, Receipt, Room, Said, Standing, Wanted};
use crate::matrix::wire::{Answered, Refusal};
use crate::members::WantedSettings;
use crate::messenger::ledger::{self, Hall};
use crate::messenger::{self as chat, MembershipChange, NewRoom, Settings};
use crate::{alarm, calls, channels, live, members};

fn standing(state: &str) -> Standing {
    match state {
        "join" => Standing::Joined,
        _ => Standing::Invited,
    }
}

fn shown(hall: Hall) -> Room {
    Room {
        id: hall.room,
        name: hall.name,
        topic: hall.topic,
        direct: hall.kind == "dm",
        past: hall.past,
        least: hall.least,
        sealed: hall.sealed,
        made_by: hall.maker,
        made_at: hall.made_at,
        standing: standing(&hall.state),
        last: hall.last,
        heard: hall.heard,
        read: hall.read,
        unread: hall.unread.max(hall.mentions),
        mentions: hall.mentions,
        typing: hall.typing,
        notify: match hall.notify.as_str() {
            "everything" => Notify::Everything,
            "mentions" => Notify::Mentions,
            _ => Notify::Nothing,
        },
    }
}

impl Desk {
    fn change(&self, room: &str, (name, topic): (Option<&str>, Option<&str>)) -> Answered<String> {
        let wanted = WantedSettings {
            name: name.map(str::to_owned),
            topic: topic.map(str::to_owned),
            listed: None,
            posts: None,
            led: None,
        };
        members::change(&self.caller, room, wanted).told()?;
        self.newest(room)
    }

    fn newest(&self, room: &str) -> Answered<String> {
        let reach = ledger::Reach {
            backward: true,
            from: None,
            limit: 1,
        };
        let lines = ledger::lines(&self.caller, room, reach).told()?;
        let last = lines.found.into_iter().next();
        last.map(|(_, _, line)| line.event)
            .ok_or_else(|| Refusal::missing("Unknown event"))
    }

    fn created(&self, wanted: &Wanted) -> Result<String> {
        let key = chat::new_id();
        if wanted.name.is_empty() && !wanted.people.is_empty() {
            let talking = channels::Talking {
                people: wanted.people.clone(),
                asks: true,
                key,
                ..channels::Talking::default()
            };
            return channels::talk_to(&self.caller, talking);
        }
        let room = chat::create(
            &self.caller,
            &NewRoom {
                name: wanted.name.clone(),
                people: wanted.people.clone(),
                direct: false,
                past: wanted.past,
                asks: true,
                sealed: false,
                key,
            },
        )?;
        let group = channels::Register {
            name: &wanted.name,
            topic: &wanted.topic,
            gathering: true,
            ..channels::Register::default()
        };
        channels::register(&self.caller, &room, group)?;
        Ok(room)
    }
}

impl Halls for Desk {
    fn rooms(&self) -> Answered<Vec<Room>> {
        let halls = ledger::halls(&self.caller, "").told()?;
        Ok(halls.into_iter().map(shown).collect())
    }

    fn room(&self, room: &str) -> Answered<Room> {
        let found = ledger::halls(&self.caller, room).told()?;
        let hall = found.into_iter().next();
        hall.map(shown)
            .ok_or_else(|| Refusal::forbidden("You are not in this room"))
    }

    fn members(&self, room: &str) -> Answered<Vec<Member>> {
        let made_at = self.room(room)?.made_at;
        let details = chat::open(&self.caller, room).told()?;
        let mut members: Vec<Member> = details
            .members
            .into_iter()
            .map(|one| Member {
                standing: standing(&one.membership),
                person: Person {
                    id: one.person,
                    name: one.name,
                },
                power: one.power,
                at: made_at,
            })
            .collect();
        members.sort_by(|one, next| one.person.id.cmp(&next.person.id));
        Ok(members)
    }

    fn receipts(&self, room: &str) -> Answered<Vec<Receipt>> {
        let found = ledger::reads(&self.caller, room).told()?;
        Ok(found
            .into_iter()
            .map(|one| Receipt {
                person: one.person,
                event: one.event,
                at: one.at,
            })
            .collect())
    }

    fn parting(&self, room: &str) -> Answered<Option<Said>> {
        let line = ledger::parting(&self.caller, room).told()?;
        Ok(line.map(|line| said(&self.device, line)))
    }

    fn create(&self, wanted: &Wanted) -> Answered<String> {
        let room = self.created(wanted).told()?;
        if wanted.sealed {
            self.seal(&room)?;
        }
        if !wanted.topic.is_empty() {
            self.change(&room, (None, Some(&wanted.topic)))?;
        }
        live::inbox_changed(&self.caller.id).told()?;
        Ok(room)
    }

    fn join(&self, room: &str) -> Answered<()> {
        self.room(room)?;
        chat::join(&self.caller, room).told()?;
        live::inbox_changed(&self.caller.id).told()?;
        live::room_changed(room).told()
    }

    fn leave(&self, room: &str) -> Answered<()> {
        self.room(room)?;
        chat::leave(&self.caller, room).told()?;
        calls::shut_out(room, &self.caller.id).told()?;
        alarm::heard(&self.caller.id, &[room.to_owned()]).told()?;
        live::inbox_changed(&self.caller.id).told()?;
        live::room_changed(room).told()
    }

    fn invite(&self, room: &str, person: &str) -> Answered<()> {
        members::invite(
            &self.caller,
            room,
            &[person.to_owned()],
            MembershipChange::Invite,
        )
        .told()
    }

    fn remove(&self, room: &str, person: &str) -> Answered<()> {
        members::remove(&self.caller, room, person).told()
    }

    fn set_name(&self, room: &str, name: &str) -> Answered<String> {
        self.change(room, (Some(name), None))
    }

    fn set_topic(&self, room: &str, topic: &str) -> Answered<String> {
        self.change(room, (None, Some(topic)))
    }

    fn seal(&self, room: &str) -> Answered<String> {
        let wanted = Settings {
            sealed: true,
            ..Settings::default()
        };
        chat::set_room(&self.caller, room, &wanted).told()?;
        self.newest(room)
    }

    fn set_power(&self, room: &str, person: &str, power: i32) -> Answered<()> {
        let role = match power {
            100.. => "admin",
            50.. => "moderator",
            _ => "member",
        };
        members::set_role(&self.caller, room, person, role).told()
    }

    fn set_notify(&self, room: &str, notify: Notify) -> Answered<()> {
        let level = match notify {
            Notify::Everything => "everything",
            Notify::Mentions => "mentions",
            Notify::Nothing => "nothing",
        };
        members::set_notify(&self.caller, room, level).told()
    }
}
