use std::cell::RefCell;
use std::rc::Rc;

use acloud::Timestamp;
use acloud::testing::StandIns;
use chat::calendar::{Attendee, Dated, Planned};

type Book = Rc<RefCell<Vec<(String, Planned)>>>;

fn seconds(local: &str) -> i64 {
    let as_utc: Timestamp = format!("{local}Z").parse().expect("a time");
    as_utc.unix_seconds() - 3600
}

fn shown((owner, planned): &(String, Planned)) -> Dated {
    let guests = std::iter::once(owner).chain(&planned.guests);
    Dated {
        uid: format!("entry of {}", planned.key),
        key: Some(planned.key.clone()),
        calendar: "personal".to_owned(),
        title: planned.title.clone(),
        place: planned.place.clone(),
        guests: guests
            .map(|person| Attendee {
                name: person.clone(),
                address: person.clone(),
            })
            .collect(),
        start: seconds(&planned.start),
        end: seconds(&planned.end),
        whole_day: false,
        busy_only: false,
    }
}

fn taken() -> Dated {
    Dated {
        uid: "of somebody else".to_owned(),
        key: None,
        calendar: "shared".to_owned(),
        title: String::new(),
        place: String::new(),
        guests: Vec::new(),
        start: seconds("2027-06-01T09:00:00"),
        end: seconds("2027-06-01T10:00:00"),
        whole_day: false,
        busy_only: true,
    }
}

pub fn stand_in(held: &mut StandIns) {
    held.peer("calendar::calendars", |(): ()| {
        Ok(vec!["personal".to_owned(), "shared".to_owned()])
    });
    let book = Book::default();
    let read = Rc::clone(&book);
    held.peer(
        "calendar::between",
        move |(_, from, to): (String, i64, i64)| {
            let me = acloud::me()?.id;
            let dates = read.borrow();
            let own = dates
                .iter()
                .filter(|(owner, planned)| *owner == me || planned.guests.contains(&me));
            let within = own
                .map(shown)
                .chain([taken()])
                .filter(|date| date.end > from && date.start < to);
            Ok(within.collect::<Vec<Dated>>())
        },
    );
    let written = Rc::clone(&book);
    held.peer("calendar::plan", move |(_, wanted): (String, Planned)| {
        let me = acloud::me()?.id;
        let mut dates = written.borrow_mut();
        dates.retain(|(owner, planned)| *owner != me || planned.key != wanted.key);
        dates.push((me, wanted));
        Ok(())
    });
    held.peer("calendar::cancel", move |(_, key): (String, String)| {
        let me = acloud::me()?.id;
        let mut dates = book.borrow_mut();
        let before = dates.len();
        dates.retain(|(owner, planned)| *owner != me || planned.key != key);
        Ok(dates.len() < before)
    });
}
