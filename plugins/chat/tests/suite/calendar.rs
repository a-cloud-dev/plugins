use std::cell::RefCell;
use std::rc::Rc;

use acloud::Timestamp;
use acloud::testing::StandIns;
use chat::calendar::{Attendee, BusyTimes, Changes, Dated, Planned, Standing, Taken};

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

fn standing(planned: &Planned) -> Standing {
    Standing {
        now: planned.clone(),
        own_rhythm: false,
        whole_day: false,
        others: vec![Attendee {
            name: String::new(),
            address: "dock@example.com".to_owned(),
        }],
    }
}

fn changed(planned: &mut Planned, wanted: Changes) {
    planned.title = wanted.title.unwrap_or_else(|| planned.title.clone());
    planned.text = wanted.text.unwrap_or_else(|| planned.text.clone());
    planned.guests = wanted.guests.unwrap_or_else(|| planned.guests.clone());
    if let Some(repeat) = wanted.repeat {
        planned.repeat = repeat;
    }
    if let Some(span) = wanted.when {
        planned.start = span.start;
        planned.end = span.end;
        planned.time_zone = span.time_zone;
    }
}

fn changing(held: &mut StandIns, book: &Book) {
    let read = Rc::clone(book);
    held.peer("calendar::meeting", move |(_, key): (String, String)| {
        let me = acloud::me()?.id;
        let dates = read.borrow();
        let mut own = dates.iter().filter(|(owner, _)| *owner == me);
        Ok(own
            .find(|(_, one)| one.key == key)
            .map(|(_, one)| standing(one)))
    });
    let written = Rc::clone(book);
    held.peer(
        "calendar::change",
        move |(_, key, wanted): (String, String, Changes)| {
            let me = acloud::me()?.id;
            let mut dates = written.borrow_mut();
            let mut own = dates.iter_mut().filter(|(owner, _)| *owner == me);
            let found = own.find(|(_, one)| one.key == key);
            Ok(found.map(|(_, one)| changed(one, wanted)).is_some())
        },
    );
}

fn times(book: &[(String, Planned)], person: String, from: i64, to: i64) -> BusyTimes {
    let own = book
        .iter()
        .filter(|(owner, one)| *owner == person || one.guests.contains(&person))
        .map(|(owner, one)| Taken {
            start: seconds(&one.start),
            end: seconds(&one.end),
            is_tentative: *owner != person,
        });
    BusyTimes {
        is_visible: person != "cleo",
        taken: own.filter(|one| one.end > from && one.start < to).collect(),
        person,
    }
}

fn asking(held: &mut StandIns, book: &Book) {
    let read = Rc::clone(book);
    held.peer(
        "calendar::busy",
        move |(people, from, to): (Vec<String>, i64, i64)| {
            let dates = read.borrow();
            let found = people.into_iter().map(|one| times(&dates, one, from, to));
            Ok(found.collect::<Vec<BusyTimes>>())
        },
    );
}

pub fn stand_in(held: &mut StandIns) {
    held.peer("calendar::calendars", |(): ()| {
        Ok(vec!["personal".to_owned(), "shared".to_owned()])
    });
    let book = Book::default();
    changing(held, &book);
    asking(held, &book);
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
