use std::cell::RefCell;
use std::rc::Rc;

use acloud::testing::StandIns;
use chat::calendar::{Date, Invited, Planned};

type Book = Rc<RefCell<Vec<(String, Planned)>>>;

fn utc(local: &str) -> String {
    let part = |from: usize, to: usize| &local[from..to];
    let hour: u32 = part(9, 11).parse().expect("an hour");
    format!(
        "{}-{}-{}T{:02}:{}:00Z",
        part(0, 4),
        part(4, 6),
        part(6, 8),
        hour - 1,
        part(11, 13)
    )
}

fn shown((owner, planned): &(String, Planned)) -> Date {
    let guests = std::iter::once(owner).chain(&planned.guests);
    Date {
        uid: format!("entry of {}", planned.key),
        key: Some(planned.key.clone()),
        title: planned.title.clone(),
        place: planned.place.clone(),
        guests: guests
            .map(|person| Invited {
                person: Some(person.clone()),
                name: person.clone(),
            })
            .collect(),
        start: utc(&planned.start),
        end: utc(&planned.end),
        all_day: false,
    }
}

pub fn stand_in(held: &mut StandIns) {
    let book = Book::default();
    let read = Rc::clone(&book);
    held.peer("calendar::between", move |(from, to): (String, String)| {
        let me = acloud::me()?.id;
        let dates = read.borrow();
        let own = dates
            .iter()
            .filter(|(owner, planned)| *owner == me || planned.guests.contains(&me));
        let within = own
            .map(shown)
            .filter(|date| date.end > from && date.start < to);
        Ok(within.collect::<Vec<Date>>())
    });
    let written = Rc::clone(&book);
    held.peer("calendar::plan", move |(wanted,): (Planned,)| {
        let me = acloud::me()?.id;
        let mut dates = written.borrow_mut();
        dates.retain(|(owner, planned)| *owner != me || planned.key != wanted.key);
        dates.push((me, wanted));
        Ok(())
    });
    held.peer("calendar::cancel", move |(key,): (String,)| {
        let me = acloud::me()?.id;
        let mut dates = book.borrow_mut();
        let before = dates.len();
        dates.retain(|(owner, planned)| *owner != me || planned.key != key);
        Ok(dates.len() < before)
    });
}
