use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use acloud::blobs;
use acloud::prelude::*;
use acloud::testing::TestApp;

use super::*;

const ADA: &str = "1";

fn app() -> TestApp {
    TestApp::start(env!("CARGO_MANIFEST_DIR")).unwrap()
}

fn raw(id: &str, subject: &str, answers: &str) -> String {
    let answers = match answers {
        "" => String::new(),
        id => format!("In-Reply-To: <{id}>\r\n"),
    };
    format!(
        "From: Lena Vogt <lena@example.com>\r\nTo: ada@example.org\r\nMessage-ID: <{id}>\r\n{answers}\
         Subject: {subject}\r\n\r\nThe boat leaves at nine.\r\n"
    )
}

fn put(person: &str, raw: &str, placed: Placed) -> Result<Option<Added>> {
    let blob = blobs::store("message.eml", "message/rfc822", raw.as_bytes())?;
    let arrived = prepare(blob)?;
    let folder = match placed.folder {
        0 => of_kind(person, INBOX)?.id.into(),
        folder => folder,
    };
    let turn = Turn::take(person)?;
    add(&turn, &arrived, &Placed { folder, ..placed })
}

fn arrive(id: &str, subject: &str, answers: &str) -> Result<Added> {
    put(ADA, &raw(id, subject, answers), Placed::default())?.ok_or_else(Error::not_found)
}

fn listed(wish: &Wish) -> Result<Vec<i64>> {
    Ok(talks(ADA, wish, None, 50)?.talks)
}

fn counts(kind: &str) -> Result<(i64, i64)> {
    let folder = of_kind(ADA, kind)?;
    Ok((folder.total, folder.unread))
}

#[test]
fn an_answer_joins_the_conversation_it_answers() {
    app()
        .run(|| {
            let first = arrive("a@x", "Boat", "")?;
            let other = arrive("b@x", "Boat", "")?;
            let answer = arrive("c@x", "Re: Boat", "A@X")?;
            assert_eq!(answer.talk, first.talk);
            assert_ne!(other.talk, first.talk);
            assert_eq!(listed(&Wish::default())?, [first.talk, other.talk]);
            let rows = rows(ADA, &[first.talk], true)?;
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].sender, "Lena Vogt <lena@example.com>");
            assert_eq!(rows[0].preview, "The boat leaves at nine.");
            assert_eq!(counts(INBOX)?, (3, 3));
            assert_eq!([first.uid, other.uid, answer.uid], [1, 2, 3]);
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_late_mail_joins_two_conversations_into_one() {
    app()
        .run(|| {
            let first = arrive("a@x", "Boat", "")?;
            let second = arrive("b@x", "Harbour", "")?;
            let both =
                raw("c@x", "Both", "").replace("Subject", "References: <a@x> <b@x>\r\nSubject");
            let joined = put(ADA, &both, Placed::default())?.unwrap();
            assert_eq!(joined.talk, first.talk);
            assert_eq!(listed(&Wish::default())?, [first.talk]);
            assert_eq!(rows(ADA, &[second.letter], false)?[0].talk, first.talk);
            assert_eq!(counts(INBOX)?, (3, 3));
            Ok(())
        })
        .unwrap();
}

#[test]
fn the_same_delivery_is_kept_once() {
    app()
        .run(|| {
            let placed = Placed {
                delivery: Some("queue-7".to_owned()),
                ..Placed::default()
            };
            assert!(put(ADA, &raw("a@x", "Boat", ""), placed.clone())?.is_some());
            assert!(put(ADA, &raw("a@x", "Boat", ""), placed.clone())?.is_none());
            assert!(put("2", &raw("a@x", "Boat", ""), placed)?.is_some());
            assert_eq!(counts(INBOX)?, (1, 1));
            Ok(())
        })
        .unwrap();
}

#[test]
fn marks_show_in_every_list_and_every_count() {
    app()
        .run(|| {
            let one = arrive("a@x", "Boat", "")?;
            let two = arrive("b@x", "Harbour", "")?;
            let marks = Marks {
                seen: Some(true),
                flagged: Some(true),
                words: Words {
                    add: vec!["Travel".to_owned(), "not a word".to_owned()],
                    ..Words::default()
                },
                ..Marks::default()
            };
            let turn = Turn::take(ADA)?;
            assert_eq!(
                mark(&turn, &Chosen::Letters(&[one.letter]), &marks)?,
                [one.uid]
            );
            assert!(mark(&turn, &Chosen::Letters(&[one.letter]), &marks)?.is_empty());
            assert_eq!(counts(INBOX)?, (2, 1));
            assert_eq!(labels(ADA)?, ["travel"]);
            let starred = Wish {
                starred: true,
                ..Wish::default()
            };
            let labelled = Wish {
                label: "travel".to_owned(),
                ..Wish::default()
            };
            let unread = Wish {
                unread: true,
                ..Wish::default()
            };
            assert_eq!(listed(&starred)?, [one.talk]);
            assert_eq!(listed(&labelled)?, [one.talk]);
            assert_eq!(listed(&unread)?, [two.talk]);
            assert!(
                listed(&Wish {
                    unread: true,
                    ..starred
                })?
                .is_empty()
            );
            assert_eq!(
                listed(&Wish {
                    text: "harb".to_owned(),
                    ..unread
                })?,
                [two.talk]
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_mail_program_may_replace_all_labels() {
    app()
        .run(|| {
            let one = arrive("a@x", "Boat", "")?;
            let turn = Turn::take(ADA)?;
            let marks = Marks {
                words: Words {
                    add: vec!["travel".to_owned()],
                    ..Words::default()
                },
                ..Marks::default()
            };
            mark(&turn, &Chosen::Letters(&[one.letter]), &marks)?;
            assert_eq!(labels(ADA)?, ["travel"]);
            let undone = Marks {
                words: Words {
                    only: Some(Vec::new()),
                    ..Words::default()
                },
                ..Marks::default()
            };
            let inbox = of_kind(ADA, INBOX)?.id.into();
            mark(&turn, &Chosen::Uids(inbox, &[one.uid]), &undone)?;
            assert!(labels(ADA)?.is_empty());
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_mail_in_the_bin_is_gone_from_everywhere_but_the_bin() {
    app()
        .run(|| {
            let one = arrive("a@x", "Boat", "")?;
            let trash = i64::from(of_kind(ADA, TRASH)?.id);
            let turn = Turn::take(ADA)?;
            move_letters(&turn, &[one.letter], trash)?;
            assert!(listed(&Wish::default())?.is_empty());
            let within = |folder: i64| Wish {
                folder: Some(folder),
                ..Wish::default()
            };
            assert_eq!(listed(&within(trash))?, [one.talk]);
            assert_eq!((counts(INBOX)?, counts(TRASH)?), ((0, 0), (1, 1)));

            remove(&turn, &[one.letter])?;
            assert!(rows(ADA, &[one.letter], false)?.is_empty());
            assert_eq!(counts(TRASH)?, (0, 0));
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_mail_program_copies_moves_and_clears_away() {
    app()
        .run(|| {
            let one = arrive("a@x", "Boat", "")?;
            let two = arrive("b@x", "Harbour", "")?;
            let inbox = i64::from(of_kind(ADA, INBOX)?.id);
            let plans = i64::from(create(ADA, "Plans")?.id);
            let turn = Turn::take(ADA)?;
            let pairs = transfer(&turn, (inbox, &[one.uid, two.uid]), plans, true)?;
            assert_eq!(pairs, [(1, 1), (2, 2)]);
            assert_eq!(rows(ADA, &[one.letter], false)?[0].folders, [inbox, plans]);
            assert_eq!(listed(&Wish::default())?.len(), 2);

            assert!(expunge(&turn, inbox, &[one.uid])?.is_empty());
            let deleted = Marks {
                deleted: Some(true),
                ..Marks::default()
            };
            mark(&turn, &Chosen::Uids(inbox, &[one.uid]), &deleted)?;
            assert_eq!(expunge(&turn, inbox, &[one.uid, two.uid])?, [one.uid]);
            assert_eq!(rows(ADA, &[one.letter], false)?[0].folders, [plans]);

            remove_folder(ADA, plans)?;
            let trash = i64::from(of_kind(ADA, TRASH)?.id);
            assert_eq!(rows(ADA, &[one.letter], false)?[0].folders, [trash]);
            assert_eq!(rows(ADA, &[two.letter], false)?[0].folders, [inbox]);
            Ok(())
        })
        .unwrap();
}

#[test]
fn folders_keep_their_names_apart() {
    app()
        .run(|| {
            let work = i64::from(create(ADA, "Work")?.id);
            create(ADA, "Work/Boats")?;
            assert!(create(ADA, "work").is_err());
            assert!(create(ADA, "Inbox").is_err());
            assert!(create(ADA, "a//b").is_err());
            rename(ADA, work, "Jobs")?;
            let names: Vec<String> = Box::open(ADA)?.0.into_iter().map(|one| one.name).collect();
            assert_eq!(names[6..], ["Jobs", "Jobs/Boats"]);
            assert!(rename(ADA, of_kind(ADA, INBOX)?.id.into(), "Mine").is_err());
            assert!(remove_folder("2", work).is_err());
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_long_list_is_read_in_pages() {
    app()
        .run(|| {
            for number in 0..7 {
                arrive(&format!("{number}@x"), "Boat", "")?;
            }
            let mut found = Vec::new();
            let mut after = None;
            loop {
                let page = talks(ADA, &Wish::default(), after.as_deref(), 3)?;
                found.extend(page.talks);
                after = page.next;
                if after.is_none() {
                    break;
                }
            }
            let mut sorted = found.clone();
            sorted.sort_unstable_by(|a, b| b.cmp(a));
            sorted.dedup();
            assert_eq!(found, sorted);
            assert_eq!(found.len(), 7);
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_phone_that_reads_while_two_write_misses_nothing() {
    let mut app = app();
    app.run(|| Box::open(ADA).map(|_| ())).unwrap();
    let writers: Vec<_> = (0..2)
        .map(|writer| {
            let session = app.session();
            thread::spawn(move || {
                let mut app = session.open().unwrap();
                for number in 0..25 {
                    app.run(|| arrive(&format!("{writer}-{number}@x"), "Boat", "").map(|_| ()))
                        .unwrap();
                }
            })
        })
        .collect();
    let mut token = "0.0".to_owned();
    let mut heard = std::collections::BTreeSet::new();
    let mut read = |app: &mut TestApp| {
        let found = app.run(|| news(ADA, &token, 7)).unwrap();
        token = found.token;
        heard.extend(found.talks);
        found.more
    };
    while writers.iter().any(|writer| !writer.is_finished()) {
        read(&mut app);
    }
    for writer in writers {
        writer.join().unwrap();
    }
    while read(&mut app) {}
    assert_eq!(heard.len(), 50);
    let (total, uids) = app
        .run(|| {
            let inbox = of_kind(ADA, INBOX)?;
            Ok((inbox.total, inbox.next_uid))
        })
        .unwrap();
    assert_eq!((total, uids), (50, 51));
}

#[test]
fn fifty_people_get_mail_at_once_and_nobody_waits_for_a_held_mailbox() {
    let mut app = app();
    let session = app.session();
    let (taken, is_taken) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let slow = thread::spawn(move || {
        let hold = || {
            Turn::take("slow")?;
            taken.send(()).map_err(Error::internal)?;
            released
                .recv_timeout(Duration::from_secs(60))
                .map_err(Error::internal)
        };
        session.open().unwrap().run(hold).unwrap();
    });
    is_taken.recv().unwrap();
    let writers: Vec<_> = (0..10)
        .map(|writer| {
            let session = app.session();
            thread::spawn(move || {
                let mut app = session.open().unwrap();
                for number in 0..5 {
                    let person = format!("p{}", writer * 5 + number);
                    let raw = raw(&format!("{person}@x"), "Boat", "");
                    let work = || put(&person, &raw, Placed::default()).map(|_| ());
                    app.run(work).unwrap();
                }
            })
        })
        .collect();
    for writer in writers {
        writer.join().unwrap();
    }
    assert!(!slow.is_finished());
    let seen = app.run(|| {
        let all = (0..50).map(|number| talks(&format!("p{number}"), &Wish::default(), None, 5));
        all.map(|page| Ok(page?.talks.len())).sum::<Result<usize>>()
    });
    assert_eq!(seen.unwrap(), 50);
    release.send(()).unwrap();
    slow.join().unwrap();
}

#[test]
fn only_real_addresses_are_read() {
    for good in ["Ada@Example.org", "a.b+boats@example.org", "a@example.org."] {
        assert!(parse_address(good).is_some(), "{good}");
    }
    for bad in [
        "ada",
        "@example.org",
        "a@b",
        "a..b@example.org",
        "a b@example.org",
        "a@-x.org",
        "a@x..org",
    ] {
        assert!(parse_address(bad).is_none(), "{bad}");
    }
}

#[test]
fn the_number_beside_the_app_is_counted_without_changing_anything() {
    app()
        .run(|| {
            assert_eq!(waiting(ADA)?, 0);
            assert!(Box::load(ADA)?.0.is_empty());
            Ok(())
        })
        .unwrap();
}
