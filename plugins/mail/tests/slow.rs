use std::time::Duration;

use acloud::db::statement;
use acloud::testing::Client;

use super::connecting::heard;
use super::kit::{Post, mailbox};
use super::outlet::{Outlet, count, letter, send, time_passes, troubles};
use super::provider::{Provider, mail};
use super::tidying::{boat, later};

const LENA: &str = "lena@example.com";
const MOST_STEPS: u64 = 1000;
const URGENT: &str =
    "UPDATE posting SET due_at = now() - interval '1 hour' WHERE parcel = mailbox * 10 + 2";

fn held_for(post: &mut Post, client: &mut Client, pause: u64) -> u64 {
    for step in 1..MOST_STEPS {
        post.app.let_pass(Duration::from_secs(pause)).unwrap();
        if client.is_closed() || client.send("250-more\r\n").is_err() {
            return step * pause;
        }
    }
    panic!("it waits for ever");
}

#[test]
fn a_server_that_talks_on_before_the_mail_is_left_in_time() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = outlet.entered();
    let time = held_for(&mut post, &mut client, 15);
    assert!((60..=135).contains(&time), "{time} seconds");
    assert_eq!(count(&mut post, "posting"), 1, "nothing went out yet");
    assert!(troubles(&mut post).is_empty());
    time_passes(&mut post);
    outlet.take();
}

#[test]
fn a_long_list_of_people_gets_more_time() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    let people: Vec<String> = (0..40).map(|one| format!("p{one}@example.com")).collect();
    let people: Vec<&str> = people.iter().map(String::as_str).collect();
    send(&mut post, letter("k1", &people, "Boat"));
    let mut client = outlet.entered();
    let mut time = 0;
    while heard(&mut client) != "DATA\r\n" {
        post.app.let_pass(Duration::from_secs(5)).unwrap();
        time += 5;
        client.send("250 good\r\n").unwrap();
    }
    assert!(time > 200, "{time} seconds");
}

#[test]
fn a_server_that_drips_its_yes_to_the_mail_is_left_in_time() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = outlet.entered();
    while heard(&mut client) != "DATA\r\n" {
        client.send("250 good\r\n").unwrap();
    }
    let mut time = 0;
    for byte in "354-go on with it, but slowly".chars().cycle() {
        post.app.let_pass(Duration::from_secs(100)).unwrap();
        time += 100;
        if client.is_closed() || client.send(byte.to_string()).is_err() {
            break;
        }
    }
    assert!(time <= 300, "{time} seconds");
    let tries = "SELECT tries FROM posting WHERE state = 'waiting'";
    let tries = post.app.run(|| statement(tries).one::<(i32,)>()).unwrap();
    assert_eq!(tries, Some((1,)), "it counts as a try");
}

#[test]
fn a_server_that_never_ends_its_last_answer_is_left_in_time() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let (mut client, _, _) = outlet.given();
    let time = held_for(&mut post, &mut client, 60);
    assert!((300..=660).contains(&time), "{time} seconds");
    assert_eq!(troubles(&mut post)[0]["kind"], "unsure");
    time_passes(&mut post);
    assert!(!outlet.is_called(), "it is not sent a second time");
}

fn two_people_wait() -> Post {
    let mut post = Post::start_connected();
    let mails =
        "INSERT INTO posting (tenant, mailbox, parcel, letter, blob, size, name, people, state,
            round, tries, due_at, until)
        SELECT c.tenant, c.id, c.id * 10 + $1, 0, '', 0, '', '[]', 'waiting', 0, 0,
            now() - interval '1 minute', now() FROM connected c";
    let make = post.app.run(|| {
        mailbox("1", "second@example.org")?;
        mailbox("2", "ben@example.org")?;
        statement(mails).bind(1_i64).execute()?;
        statement(mails).bind(2_i64).execute()
    });
    make.unwrap();
    post
}

fn person_of(mailbox: i64) -> acloud::Result<String> {
    mail::connected::person_of(&mail::connected::owner(mailbox.into()))
}

fn claimed() -> acloud::Result<Option<String>> {
    let one = mail::posting::next()?;
    one.map(|one| person_of(one.mailbox)).transpose()
}

#[test]
fn two_posters_at_once_never_take_two_mails_of_one_person() {
    let mut post = two_people_wait();
    let session = post.app.session();
    let (first, second, third) = post
        .app
        .run(|| {
            let first = claimed()?;
            let other = std::thread::spawn(move || {
                let mut app = session.open()?;
                app.run(|| statement(URGENT).execute())?;
                let second = app.run(claimed)?;
                Ok::<_, acloud::Error>((second, app.run(claimed)?))
            });
            let (second, third) = other.join().unwrap()?;
            Ok((first, second, third))
        })
        .unwrap();
    let mut both = [first.unwrap(), second.unwrap()];
    both.sort();
    assert_eq!(both, ["1", "2"], "each person has one poster");
    assert_eq!(third, None, "and nobody waits for the lock of another");
    assert_eq!(post.app.run(claimed).unwrap(), None);
}

#[test]
fn a_poster_that_is_gone_frees_the_way_after_its_time() {
    let mut post = two_people_wait();
    assert!(post.app.run(claimed).unwrap().is_some());
    assert!(post.app.run(claimed).unwrap().is_some());
    assert_eq!(post.app.run(claimed).unwrap(), None);
    let late = "UPDATE posting SET due_at = now() - interval '1 second' WHERE state = 'talking'";
    post.app.run(|| statement(late).execute()).unwrap();
    assert!(post.app.run(claimed).unwrap().is_some());
}

fn dripped(post: &mut Post, provider: &mut Provider, word: &str) -> u64 {
    let mut both = provider.meet(post);
    for _ in 0..MOST_STEPS {
        if provider.said.contains(word) {
            break;
        }
        provider.carry(&mut both, 1);
    }
    assert!(provider.said.contains(word), "{}", provider.said);
    for step in 1..MOST_STEPS {
        post.app.let_pass(Duration::from_secs(30)).unwrap();
        if both.0.is_closed() || both.0.send("* OK slowly\r\n").is_err() {
            return step * 30;
        }
    }
    panic!("it waits for ever");
}

#[test]
fn a_server_that_drips_during_a_change_is_left_long_before_the_hold_ends() {
    for word in ["UID STORE", "UID COPY"] {
        let (mut post, mut provider, boat) = boat();
        provider.lacks = vec!["MOVE"];
        let act = if word == "UID STORE" { "star" } else { "trash" };
        post.deed(act, &[&boat], "inbox", "");
        provider.call(&mut post);
        let time = dripped(&mut post, &mut provider, word);
        assert!((60..=180).contains(&time), "{word}: {time} seconds");
        later(&mut post);
        provider.whole(&mut post);
    }
}

#[test]
fn a_server_that_drips_a_mail_is_left_before_the_hold_ends() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", &mail("Boat"));
    });
    let time = dripped(&mut post, &mut provider, "BODY.PEEK");
    assert!((60..=480).contains(&time), "{time} seconds");
}

fn fetched() -> acloud::Result<Option<String>> {
    let one = mail::connected::claim()?;
    one.map(|one| person_of(one.id)).transpose()
}

fn many_mailboxes(people: &[&'static str], each: usize) -> Post {
    let mut post = Post::start_connected();
    let made = post.app.run(|| {
        statement("DELETE FROM connected").execute()?;
        for person in people {
            for one in 0..each {
                mailbox(person, &format!("{person}-{one}@example.net"))?;
            }
        }
        statement("UPDATE connected SET due_at = now() - id * interval '1 second'").execute()
    });
    made.unwrap();
    post
}

#[test]
fn one_person_holds_only_part_of_the_fetchers() {
    let mut post = many_mailboxes(&["1"], 10);
    post.app.run(|| mailbox("2", "ben@example.net")).unwrap();
    let mut held: Vec<Option<String>> = (0..8).map(|_| post.app.run(fetched).unwrap()).collect();
    held.sort();
    let all: Vec<&str> = held.iter().flatten().map(String::as_str).collect();
    assert_eq!(all, ["1", "1", "2"]);
}

#[test]
fn one_server_holds_only_part_of_the_fetchers() {
    let mut post = many_mailboxes(&["1", "2", "3", "4", "5", "6"], 1);
    post.app
        .run(|| {
            mailbox("7", "gus@example.org")?;
            statement("UPDATE connected SET server = 'imap.example.org' WHERE person = '7'")
                .execute()
        })
        .unwrap();
    let held: Vec<String> = (0..8)
        .filter_map(|_| post.app.run(fetched).unwrap())
        .collect();
    assert_eq!(held.len(), 5, "{held:?}");
    assert!(held.contains(&"7".to_owned()));
}

#[test]
fn a_fetcher_that_ends_makes_room_and_one_that_is_gone_does_so_after_its_time() {
    let mut post = many_mailboxes(&["1"], 4);
    let first = post.app.run(mail::connected::claim).unwrap().unwrap();
    assert!(post.app.run(fetched).unwrap().is_some());
    assert!(post.app.run(fetched).unwrap().is_none());
    let done = mail::connected::Outcome::Fetched(true);
    post.app
        .run(|| mail::connected::settle(first.id, first.round, &done))
        .unwrap();
    assert!(post.app.run(fetched).unwrap().is_some());
    assert!(post.app.run(fetched).unwrap().is_none());
    let over = "UPDATE connected SET busy_until = now() - interval '1 second'";
    post.app.run(|| statement(over).execute()).unwrap();
    assert!(post.app.run(fetched).unwrap().is_some());
}

#[test]
fn fetchers_that_start_at_the_same_moment_keep_to_the_measure() {
    let post = many_mailboxes(&["1"], 10);
    let sessions: Vec<_> = (0..8).map(|_| post.app.session()).collect();
    let held: Vec<bool> = std::thread::scope(|scope| {
        let work = sessions.into_iter().map(|session| {
            scope.spawn(move || session.open().unwrap().run(fetched).unwrap().is_some())
        });
        let work: Vec<_> = work.collect();
        work.into_iter().map(|one| one.join().unwrap()).collect()
    });
    assert_eq!(held.iter().filter(|is| **is).count(), 2);
}
