use std::cell::RefCell;
use std::rc::Rc;

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use mail::calendar::{Invited, Reply};

use crate::kit::Post;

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
    let id = post.arrive("lena@example.com", "Boat day", "Will you come?");
    for (name, media_type) in files {
        let mut held = post.app.stand_ins();
        held.add_mail_attachment("1", &id, name, media_type, FILE);
    }
    id
}

fn body(post: &mut Post, id: &str) -> Value {
    post.page(&format!("/?open={id}"))["open"]["messages"][0]["body"].clone()
}

#[test]
fn an_invitation_is_found_in_every_usual_shape_and_listed_once() {
    let mut post = Post::start();
    let hidden = ("attachment-1.calendar", "text/calendar; method=REQUEST");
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
        "calendar::respond",
        move |(text, answer): (String, Reply)| {
            assert_eq!(text.as_bytes(), FILE);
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
    assert_eq!(read, json!({"missing": true, "event": null}));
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
