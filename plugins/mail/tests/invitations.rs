use std::cell::RefCell;
use std::rc::Rc;

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use mail::calendar::{Dated, Invited, Reply};

use super::connecting::{add, connect, start};
use super::handing::left_to_ben;
use super::kit::Post;

const FILE: &[u8] = b"BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nEND:VCALENDAR\r\n";

type File = (&'static str, &'static str);

fn invited(answer: Option<Reply>) -> Invited {
    Invited {
        title: "Boat day".to_owned(),
        start: 1_800_000_000,
        end: 1_800_003_600,
        whole_day: false,
        repeats: false,
        place: "Pier 4".to_owned(),
        organizer: "Lena Park".to_owned(),
        address: "lena@example.com".to_owned(),
        is_guest: true,
        answer,
        called_off: false,
        outdated: false,
    }
}

fn with_files(post: &mut Post, files: &[File]) -> String {
    let files: Vec<(&str, &str, &[u8])> = files
        .iter()
        .map(|(name, kind)| (*name, *kind, FILE))
        .collect();
    post.arrive_with("lena@example.com", "Boat day", "Will you come?", &files)
}

fn body(post: &mut Post, id: &str) -> Value {
    post.page(&format!("/?open={id}"))["open"]["messages"][0]["body"].clone()
}

#[test]
fn an_invitation_is_found_in_every_usual_shape_and_listed_once() {
    let mut post = Post::start();
    let hidden = ("", "text/calendar; method=REQUEST");
    let shapes: [(&[File], Value, usize); 5] = [
        (&[hidden], json!(0), 1),
        (&[hidden, ("invite.ics", "application/ics")], json!(0), 1),
        (&[("invite.ics", "application/ics")], json!(0), 1),
        (
            &[
                ("map.png", "image/png"),
                ("day.ics", "application/octet-stream"),
            ],
            json!(1),
            2,
        ),
        (&[("map.png", "image/png")], Value::Null, 1),
    ];
    for (files, index, listed) in shapes {
        let id = with_files(&mut post, files);
        let tiles = post.page("/")["list"]["rows"][0]["tiles"].clone();
        assert_eq!(tiles.as_array().map(Vec::len), Some(listed));
        let body = body(&mut post, &id);
        assert_eq!(body["invitation"], index);
        assert_eq!(body["files"].as_array().map(Vec::len), Some(listed));
    }
}

#[test]
fn an_invitation_is_read_and_answered_by_the_calendar_app() {
    let mut post = Post::start();
    let id = with_files(&mut post, &[("invite.ics", "text/calendar")]);
    let given: Rc<RefCell<Option<Reply>>> = Rc::default();
    let (seen, heard) = (Rc::clone(&given), Rc::clone(&given));
    let mut held = post.app.stand_ins();
    held.peer("calendar::invitation", move |(text,): (String,)| {
        assert_eq!(text.as_bytes(), FILE);
        Ok(Some(invited(*seen.borrow())))
    });
    held.peer(
        "calendar::respond_to",
        move |(text, sender, answer): (String, String, Reply)| {
            assert_eq!(text.as_bytes(), FILE);
            assert_eq!(sender, "lena@example.com");
            heard.replace(Some(answer));
            Ok(())
        },
    );
    drop(held);

    let read = Post::told(post.get(&format!("/invitation?message={id}&index=0")));
    assert_eq!(read["missing"], false);
    assert_eq!(read["event"]["title"], "Boat day");
    assert_eq!(read["event"]["start"], "2027-01-15T08:00:00Z");
    assert_eq!(read["event"]["answer"], "");

    for answer in ["yes", "maybe", "no"] {
        let input = json!({"message": id, "index": 0, "answer": answer});
        let told = Post::told(post.post("/invitation", input));
        assert_eq!(told["event"]["answer"], answer);
    }
}

#[test]
fn without_the_calendar_app_the_mail_opens_and_says_so() {
    let mut post = Post::start();
    let id = with_files(&mut post, &[("invite.ics", "text/calendar")]);
    assert_eq!(body(&mut post, &id)["invitation"], 0);
    let read = Post::told(post.get(&format!("/invitation?message={id}&index=0")));
    assert_eq!(read, json!({"missing": true, "event": null, "facts": null}));
}

#[test]
fn without_the_calendar_app_the_mail_still_says_when_and_where() {
    let mut post = Post::start();
    let file = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART:20270102T170000Z\r\nSUMMARY:Dinner\r\nLOCATION:Pier 4\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let files: [(&str, &str, &[u8]); 1] = [("a.ics", "text/calendar", file)];
    let id = post.arrive_with("lena@example.com", "Dinner", "Come", &files);
    let read = Post::told(post.get(&format!("/invitation?message={id}&index=0")));
    assert_eq!(read["facts"]["title"], "Dinner");
    assert_eq!(read["facts"]["place"], "Pier 4");
    assert_eq!(read["facts"]["start"], "2027-01-02T17:00:00Z");
}

#[test]
fn only_a_calendar_file_of_ones_own_mail_is_handed_over() {
    let mut post = Post::start();
    let id = with_files(
        &mut post,
        &[("map.png", "image/png"), ("a.ics", "text/calendar")],
    );
    let mut held = post.app.stand_ins();
    held.peer("calendar::invitation", |_: (String,)| Ok(None::<Invited>));
    drop(held);

    let path = |index: u32| format!("/invitation?message={id}&index={index}");
    assert_eq!(post.get(&path(0)), Answer::NotFound);
    let wrong = json!({"message": id, "index": 1, "answer": "perhaps"});
    assert!(matches!(
        post.post("/invitation", wrong),
        Answer::Invalid(_)
    ));
    assert_eq!(Post::told(post.get(&path(1)))["event"], Value::Null);
    assert_eq!(post.ben().get(&path(1)), Answer::NotFound);
}

fn dated(title: &str, start: i64, end: i64) -> Dated {
    Dated {
        uid: title.to_owned(),
        key: None,
        calendar: "home".to_owned(),
        title: title.to_owned(),
        place: String::new(),
        guests: Vec::new(),
        start,
        end,
        whole_day: false,
        busy_only: title.is_empty(),
    }
}

#[test]
fn dates_at_the_same_time_are_named_but_not_the_event_itself() {
    let mut post = Post::start();
    let id = with_files(&mut post, &[("invite.ics", "text/calendar")]);
    let (start, end) = (1_800_000_000, 1_800_003_600);
    let mut held = post.app.stand_ins();
    held.peer("calendar::invitation", |_: (String,)| {
        Ok(Some(invited(Some(Reply::Yes))))
    });
    held.peer("calendar::between", move |asked: (String, i64, i64)| {
        assert_eq!(asked, ("mail".to_owned(), start, end));
        let whole = Dated {
            whole_day: true,
            ..dated("Holiday", start - 3_600, end + 3_600)
        };
        Ok(vec![
            whole,
            dated("Before", start - 3_600, start),
            dated("Boat day", start, end),
            dated("Choir", start + 1_800, end + 1_800),
            dated("", start, start + 600),
        ])
    });
    drop(held);

    let read = Post::told(post.get(&format!("/invitation?message={id}&index=0")));
    let clashes = read["event"]["clashes"].as_array().unwrap();
    let titles: Vec<&Value> = clashes.iter().map(|one| &one["title"]).collect();
    assert_eq!(titles, ["Choir", ""]);
}

#[test]
fn an_answer_reaches_the_calendar_by_itself_and_once() {
    let mut post = Post::start();
    with_files(&mut post, &[("old.ics", "text/calendar")]);
    post.learn();
    let given: Rc<RefCell<Vec<String>>> = Rc::default();
    let heard = Rc::clone(&given);
    let mut held = post.app.stand_ins();
    held.peer(
        "calendar::arrived",
        move |(text, sender): (String, String)| {
            assert_eq!(text.as_bytes(), FILE);
            heard.borrow_mut().push(sender);
            Ok(true)
        },
    );
    drop(held);

    with_files(&mut post, &[("map.png", "image/png")]);
    with_files(
        &mut post,
        &[("map.png", "image/png"), ("reply.ics", "text/calendar")],
    );
    post.ask("/index", json!({}));
    post.ask("/index", json!({}));
    assert_eq!(*given.borrow(), ["lena@example.com"]);
}

#[test]
fn the_calendar_learns_the_own_addresses_before_it_is_asked() {
    let mut post = Post::start();
    let id = with_files(&mut post, &[("invite.ics", "text/calendar")]);
    let own: Rc<RefCell<Vec<String>>> = Rc::default();
    let (told, known) = (Rc::clone(&own), Rc::clone(&own));
    let mut held = post.app.stand_ins();
    held.peer("calendar::reached_at", move |(all,): (Vec<String>,)| {
        told.replace(all);
        Ok(())
    });
    held.peer("calendar::invitation", move |_: (String,)| {
        assert!(!known.borrow().is_empty());
        Ok(Some(invited(None)))
    });
    drop(held);

    post.get(&format!("/invitation?message={id}&index=0"));
    let given = post.page("/")["frame"]["identities"][0]["address"].clone();
    assert_eq!(json!(*own.borrow()), json!([given]));
}

#[test]
fn an_answer_is_no_trouble_without_a_calendar() {
    let mut post = Post::start();
    post.learn();
    with_files(&mut post, &[("reply.ics", "text/calendar")]);
    post.ask("/index", json!({}));
    assert_eq!(post.subjects("/"), ["Boat day"]);
}

#[test]
fn the_calendar_learns_an_address_at_the_first_visit() {
    let mut post = Post::start();
    let own: Rc<RefCell<Vec<String>>> = Rc::default();
    let told = Rc::clone(&own);
    let hear = move |(all,): (Vec<String>,)| {
        told.replace(all);
        Ok(())
    };
    post.app.stand_ins().peer("calendar::reached_at", hear);
    post.learn();
    assert_eq!(*own.borrow(), ["1@example.org"]);
}

fn told(post: &mut Post) -> Rc<RefCell<Vec<Vec<String>>>> {
    let calls: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
    let heard = Rc::clone(&calls);
    let mut held = post.app.stand_ins();
    held.peer("calendar::reached_at", move |(all,): (Vec<String>,)| {
        heard.borrow_mut().push(all);
        Ok(())
    });
    held.peer("calendar::invitation", |_: (String,)| {
        Ok(Some(invited(None)))
    });
    held.peer("calendar::respond_to", |_: (String, String, Reply)| Ok(()));
    held.peer("calendar::arrived", |_: (String, String)| Ok(true));
    drop(held);
    calls
}

fn go_through(post: &mut Post, key: &str) {
    let id = with_files(post, &[("reply.ics", "text/calendar")]);
    while post.ask(&format!("/index?box={key}"), json!({}))["complete"] != true {}
    post.ask(&format!("/index?box={key}"), json!({}));
    post.get(&format!("/invitation?box={key}&message={id}&index=0"));
    post.post(
        &format!("/invitation?box={key}"),
        json!({"message": id, "index": 0, "answer": "yes"}),
    );
}

#[test]
fn whoever_got_the_mail_answers_invitations_as_themselves() {
    let mut post = left_to_ben();
    let calls = told(&mut post);
    go_through(&mut post, "left1");
    assert!(calls.borrow().len() >= 3);
    for own in calls.borrow().iter() {
        assert_eq!(*own, ["2@example.org"]);
    }
}

#[test]
fn a_connected_mailbox_adds_its_address_and_takes_none_away() {
    let mut post = start();
    let id = add(&mut post, "ada@web.de");
    let calls = told(&mut post);
    post.learn();
    assert_eq!(calls.borrow_mut().pop().unwrap(), ["1@example.org"]);
    calls.borrow_mut().clear();

    connect(&mut post);
    go_through(&mut post, &id.to_string());
    assert!(calls.borrow().len() >= 2);
    for own in calls.borrow().iter() {
        assert_eq!(*own, ["1@example.org", "ada@web.de"]);
    }
}
