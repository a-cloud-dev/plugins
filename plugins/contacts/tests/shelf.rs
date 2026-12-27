use std::collections::BTreeSet;
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::Duration;

use acloud::db::statement;
use acloud::testing::TestApp;
use acloud::{ErrorKind, Result};
use contacts::shelf::{self, Changes, Face, Right, Shelf, Version};

use crate::kit::{Kit, News, card, news, write};

fn first(app: &mut TestApp) -> Shelf {
    app.run(shelf::readable).expect("address books").remove(0)
}

fn named(app: &mut TestApp, name: &str) -> Shelf {
    let all = app.run(shelf::readable).expect("address books");
    let mut found = all.into_iter().filter(|shelf| shelf.name == name);
    found.next().expect("the address book")
}

fn add(app: &mut TestApp, shelf: &Shelf, uid: &str) -> Result<()> {
    let mut changes = Changes::default();
    changes.add(&shelf.id, uid, card(uid, &format!("Ida {uid}"), ""));
    app.run(|| write(changes))
}

fn remove(app: &mut TestApp, shelf: &Shelf, uid: &str) {
    let held = all_news(app, shelf, None);
    let entry = held.changed.iter().find(|entry| entry.uid == uid);
    let version = Version {
        shelf: shelf.id.clone(),
        uid: uid.to_owned(),
        etag: entry.expect("it is there").etag.clone(),
    };
    let mut changes = Changes::default();
    changes.remove(version);
    app.run(|| write(changes)).expect("removed");
}

fn all_news(app: &mut TestApp, shelf: &Shelf, token: Option<&str>) -> News {
    app.run(|| news(shelf, token, 500)).expect("news")
}

fn uids(news: &News) -> Vec<&str> {
    news.changed
        .iter()
        .map(|entry| entry.uid.as_str())
        .collect()
}

#[test]
fn a_person_starts_with_one_address_book_of_their_own() {
    let mut kit = Kit::start();
    let mine = first(&mut kit.app);
    assert!(mine.is_default && mine.right == Right::Owner);
    assert_eq!(
        (mine.name.as_str(), mine.owner_name.as_str()),
        ("Contacts", "Ada Berg")
    );
    assert_eq!(first(&mut kit.app).id, mine.id);
    kit.ben();
    assert_ne!(first(&mut kit.app).id, mine.id);
}

#[test]
fn what_changed_since_is_told_once_and_what_is_gone_too() {
    let mut kit = Kit::start();
    let app = &mut kit.app;
    let shelf = first(app);
    for uid in ["a", "b", "c"] {
        add(app, &shelf, uid).expect("added");
    }
    let start = all_news(app, &shelf, None);
    assert_eq!(uids(&start), ["a", "b", "c"]);
    assert_eq!(start.token, first(app).token);
    remove(app, &shelf, "a");
    remove(app, &shelf, "b");
    add(app, &shelf, "b").expect("added again");
    let later = all_news(app, &shelf, Some(&start.token));
    assert_eq!(uids(&later), ["b"]);
    assert_eq!(later.removed, ["a"]);
    assert!(all_news(app, &shelf, Some(&later.token)).changed.is_empty());
    for bad in ["99", "x", ""] {
        let refused = app.run(|| news(&shelf, Some(bad), 500));
        assert!(refused.is_err_and(|error| error.kind() == ErrorKind::Invalid));
    }
}

#[test]
fn a_first_round_in_pages_misses_nothing_that_goes_meanwhile() {
    let mut kit = Kit::start();
    let app = &mut kit.app;
    let shelf = first(app);
    for uid in ["a", "b", "c", "d"] {
        add(app, &shelf, uid).expect("added");
    }
    let page = app.run(|| news(&shelf, None, 2)).expect("a page");
    assert_eq!((uids(&page), page.more), (vec!["a", "b"], true));
    remove(app, &shelf, "a");
    remove(app, &shelf, "c");
    let rest = all_news(app, &shelf, Some(&page.token));
    assert_eq!(uids(&rest), ["d"]);
    assert_eq!(rest.removed, ["a", "c"]);
    assert!(!rest.more);
}

#[test]
fn traces_end_after_ninety_days_and_old_places_start_again() {
    let mut kit = Kit::start();
    let app = &mut kit.app;
    let shelf = first(app);
    add(app, &shelf, "a").expect("added");
    let old = all_news(app, &shelf, None).token;
    add(app, &shelf, "b").expect("added");
    remove(app, &shelf, "a");
    let now = all_news(app, &shelf, None).token;
    app.run(|| {
        statement("UPDATE gone SET at = now() - interval '91 days'").execute()?;
        acloud::db::save()?;
        shelf::forget_old()
    })
    .expect("forgotten");
    let refused = app.run(|| news(&shelf, Some(&old), 500));
    assert!(refused.is_err_and(|error| error.kind() == ErrorKind::Invalid));
    assert!(all_news(app, &shelf, Some(&now)).changed.is_empty());
    assert_eq!(uids(&all_news(app, &shelf, None)), ["b"]);
}

#[test]
fn a_card_somebody_else_changed_is_not_written_over() {
    let mut kit = Kit::start();
    let app = &mut kit.app;
    let shelf = first(app);
    add(app, &shelf, "a").expect("added");
    let before = first(app).token;
    let version = || Version {
        shelf: shelf.id.clone(),
        uid: "a".to_owned(),
        etag: "stale".to_owned(),
    };
    let mut wrong = Vec::new();
    let mut changes = Changes::default();
    changes.replace(version(), card("a", "Ida Holm", ""));
    wrong.push((changes, ErrorKind::Conflict));
    let mut changes = Changes::default();
    changes.add(&shelf.id, "b", card("b", "Ben Cole", ""));
    changes.remove(version());
    wrong.push((changes, ErrorKind::Conflict));
    let mut changes = Changes::default();
    changes.add(&shelf.id, "a", card("a", "Ida Lund", ""));
    wrong.push((changes, ErrorKind::Conflict));
    let mut changes = Changes::default();
    changes.add(&shelf.id, "c", card("other", "Ida Lund", ""));
    wrong.push((changes, ErrorKind::Invalid));
    for (changes, kind) in wrong {
        let refused = app.run(|| write(changes));
        assert!(refused.is_err_and(|error| error.kind() == kind));
    }
    assert_eq!(first(app).token, before);
    assert_eq!(uids(&all_news(app, &shelf, None)), ["a"]);
}

#[test]
fn a_card_with_a_large_photo_comes_back_byte_for_byte() {
    let mut kit = Kit::start();
    let app = &mut kit.app;
    let shelf = first(app);
    let line = format!("NOTE;X-PART=1:äöü€ {}\n", "a".repeat(60));
    let text = card("big", "Ida Lund", &line.repeat(8_000));
    assert!(text.len() > 600_000);
    let mut changes = Changes::default();
    changes.add(&shelf.id, "big", text.clone());
    changes.add(&shelf.id, "small", card("small", "Ben Cole", ""));
    app.run(|| write(changes)).expect("written");
    let held = all_news(app, &shelf, None);
    assert_eq!(uids(&held), ["big", "small"]);
    assert!(held.changed[0].data == text);
}

#[test]
fn a_card_moves_to_another_book_and_leaves_a_trace() {
    let mut kit = Kit::start();
    let app = &mut kit.app;
    app.run(|| shelf::create(Face::from("Harbour")))
        .expect("made");
    let (from, to) = (first(app), named(app, "Harbour"));
    add(app, &from, "a").expect("added");
    let (here, there) = (all_news(app, &from, None), all_news(app, &to, None));
    let mut changes = Changes::default();
    let version = Version {
        shelf: from.id.clone(),
        uid: "a".to_owned(),
        etag: here.changed[0].etag.clone(),
    };
    changes.relocate(version, &to.id);
    app.run(|| write(changes)).expect("moved");
    assert_eq!(all_news(app, &from, Some(&here.token)).removed, ["a"]);
    let reached = all_news(app, &to, Some(&there.token));
    assert_eq!(uids(&reached), ["a"]);
    assert_eq!(reached.changed[0].data, here.changed[0].data);
}

#[test]
fn two_writers_and_a_reader_in_between_lose_no_change() {
    const EACH: usize = 40;
    let mut kit = Kit::start();
    let shelf = first(&mut kit.app);
    let writers = ["x", "y"].map(|who| {
        let (session, shelf) = (kit.app.session(), shelf.clone());
        thread::spawn(move || {
            let mut app = session.open().expect("a second session");
            for at in 0..EACH {
                add(&mut app, &shelf, &format!("{who}{at}")).expect("added");
            }
        })
    });
    let mut seen = BTreeSet::new();
    let mut token = None;
    let mut rounds = 0;
    loop {
        let is_last = writers.iter().all(thread::JoinHandle::is_finished);
        let page = kit.app.run(|| news(&shelf, token.as_deref(), 7));
        let page = page.expect("news");
        seen.extend(page.changed.into_iter().map(|entry| entry.uid));
        token = Some(page.token);
        rounds += 1;
        if is_last && !page.more {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    for writer in writers {
        writer.join().expect("the writer ends");
    }
    assert_eq!(seen.len(), 2 * EACH, "after {rounds} rounds");
    assert_eq!(token.as_deref(), Some("80"));
}

#[test]
fn fifty_people_write_in_fifty_books_and_nobody_waits_for_another_book() {
    const PEOPLE: usize = 50;
    let mut kit = Kit::start();
    let held = first(&mut kit.app);
    let (tell, done) = mpsc::channel();
    let together = Arc::new(Barrier::new(PEOPLE));
    for at in 0..PEOPLE {
        let (session, tell) = (kit.app.session(), tell.clone());
        let together = Arc::clone(&together);
        thread::spawn(move || {
            let mut app = session.open().expect("a session");
            app.sign_in(&format!("{}", at + 100), "Somebody");
            let shelf = first(&mut app);
            together.wait();
            for card in 0..5 {
                add(&mut app, &shelf, &format!("c{card}")).expect("added");
            }
            tell.send(first(&mut app).token).expect("told");
        });
    }
    let tokens = kit.app.run(|| {
        statement("UPDATE address_book SET turn = turn WHERE id = $1")
            .bind(held.id.parse::<i64>().expect("a number"))
            .execute()?;
        let wait = |_| done.recv_timeout(Duration::from_secs(20));
        Ok((0..PEOPLE).map(wait).collect::<Vec<_>>())
    });
    let tokens = tokens.expect("the first book stays locked meanwhile");
    assert!(tokens.iter().all(|token| token.as_deref() == Ok("5")));
}
