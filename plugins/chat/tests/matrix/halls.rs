use chat::matrix::house::{Halls, Member, Notify, Receipt, Room, Said, Standing, Wanted, What};
use chat::matrix::wire::{Answered, Refusal};

use crate::city::{Hall, person};
use crate::desk::{Desk, summary};

impl Halls for Desk<'_> {
    fn rooms(&self) -> Answered<Vec<Room>> {
        let (me, city) = (self.me(), self.city.borrow());
        let halls = city.halls.iter();
        Ok(halls
            .filter_map(|(id, hall)| summary(id, hall, &me))
            .collect())
    }

    fn room(&self, room: &str) -> Answered<Room> {
        let (me, city) = (self.me(), self.city.borrow());
        summary(room, city.hall(room, &me)?, &me).ok_or_else(|| Refusal::missing("Unknown room"))
    }

    fn members(&self, room: &str) -> Answered<Vec<Member>> {
        let (me, city) = (self.me(), self.city.borrow());
        let hall = city.hall(room, &me)?;
        let seats = hall.seats.iter();
        Ok(seats
            .filter_map(|(id, seat)| {
                Some(Member {
                    person: person(id),
                    standing: seat.standing?,
                    power: seat.power,
                    at: hall.made_at,
                })
            })
            .collect())
    }

    fn receipts(&self, room: &str) -> Answered<Vec<Receipt>> {
        Ok(self.city.borrow().receipts(room))
    }

    fn parting(&self, room: &str) -> Answered<Option<Said>> {
        let (me, city) = (self.me(), self.city.borrow());
        let said = city.halls.get(room).into_iter().flat_map(|hall| &hall.said);
        Ok(said
            .rev()
            .find(|one| matches!(&one.what, What::Member { whom, state } if whom.id == me && state == "leave"))
            .cloned())
    }

    fn create(&self, wanted: &Wanted) -> Answered<String> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        let (room, at) = (city.id("room"), city.tick());
        let hall = Hall {
            name: wanted.name.clone(),
            topic: wanted.topic.clone(),
            direct: wanted.direct,
            sealed: wanted.sealed,
            past: wanted.past,
            made_by: me.clone(),
            made_at: at,
            ..Hall::default()
        };
        city.halls.insert(room.clone(), hall);
        city.seat(&room, &me, &me, Some(Standing::Joined));
        if let Some(seat) = city.hall_mut(&room, &me)?.seats.get_mut(&me) {
            seat.power = 100;
        }
        for other in &wanted.people {
            city.seat(&room, &me, other, Some(Standing::Invited));
        }
        Ok(room)
    }

    fn join(&self, room: &str) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.hall(room, &me)?;
        city.seat(room, &me, &me, Some(Standing::Joined));
        Ok(())
    }

    fn leave(&self, room: &str) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.hall(room, &me)?;
        city.seat(room, &me, &me, None);
        Ok(())
    }

    fn invite(&self, room: &str, person: &str) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.hall(room, &me)?;
        city.seat(room, &me, person, Some(Standing::Invited));
        Ok(())
    }

    fn remove(&self, room: &str, person: &str) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.manages(room, &me)?;
        city.seat(room, &me, person, None);
        Ok(())
    }

    fn set_name(&self, room: &str, name: &str) -> Answered<String> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.manages(room, &me)?;
        name.clone_into(&mut city.hall_mut(room, &me)?.name);
        Ok(city.say(room, &me, What::Name(name.to_owned())).event)
    }

    fn set_topic(&self, room: &str, topic: &str) -> Answered<String> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.manages(room, &me)?;
        topic.clone_into(&mut city.hall_mut(room, &me)?.topic);
        Ok(city.say(room, &me, What::Topic(topic.to_owned())).event)
    }

    fn seal(&self, room: &str) -> Answered<String> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.manages(room, &me)?;
        city.hall_mut(room, &me)?.sealed = true;
        Ok(city.say(room, &me, What::Sealing).event)
    }

    fn set_power(&self, room: &str, person: &str, power: i32) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        city.manages(room, &me)?;
        if let Some(seat) = city.hall_mut(room, &me)?.seats.get_mut(person) {
            seat.power = power;
        }
        city.say(room, &me, What::Power);
        Ok(())
    }

    fn set_notify(&self, room: &str, notify: Notify) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        if let Some(seat) = city.hall_mut(room, &me)?.seats.get_mut(&me) {
            seat.notify = notify;
        }
        Ok(())
    }
}
