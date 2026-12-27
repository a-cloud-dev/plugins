use crate::kit::{Post, refused};
use acloud::serde_json::json;

#[test]
fn archiving_moves_out_of_the_inbox_and_can_be_undone() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");

    let undo = post.deed("archive", &[&id], "inbox", "");
    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects("/?in=all"), ["Boat"]);

    post.post("/undo", undo);
    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn deleting_goes_to_the_trash_first_and_then_for_good() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");

    post.deed("trash", &[&id], "inbox", "");
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    assert!(post.subjects("/?in=all").is_empty());
    post.deed("inbox", &[&id], "trash", "");
    assert_eq!(post.subjects("/"), ["Boat"]);
    post.deed("trash", &[&id], "inbox", "");
    post.deed("delete", &[&id], "trash", "");

    assert!(post.subjects("/?in=trash").is_empty());
}

#[test]
fn deleting_for_good_leaves_what_is_not_in_the_trash() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");

    post.deed("delete", &[&id], "inbox", "");

    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn the_trash_and_spam_are_emptied() {
    let mut post = Post::start();
    for number in 0..3 {
        let id = post.arrive("lena@example.com", &format!("Old {number}"), "Text");
        post.deed(
            if number == 0 { "spam" } else { "trash" },
            &[&id],
            "inbox",
            "",
        );
    }

    for place in ["spam", "trash"] {
        let answer = post.ask("/empty", json!({"place": place}));
        assert_eq!(answer["complete"], true);
        assert!(post.subjects(&format!("/?in={place}")).is_empty());
    }
}

#[test]
fn reading_and_starring_are_undone() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");

    let read = post.deed("read", &[&id], "inbox", "");
    post.deed("star", &[&id], "inbox", "");
    let row = post.row("/?in=starred", "Boat");
    assert_eq!(
        (&row["unread"], &row["starred"]),
        (&json!(false), &json!(true))
    );
    assert!(post.subjects("/?unread=1").is_empty());

    post.post("/undo", read);
    post.deed("unstar", &[&id], "inbox", "");
    assert_eq!(post.row("/", "Boat")["unread"], true);
    assert!(post.subjects("/?in=starred").is_empty());
}

#[test]
fn labels_are_made_given_renamed_and_removed() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    let label = post.ask("/labels", json!({"name": "Büro & Hafen", "colour": "teal"}));
    let keyword = label["keyword"].as_str().unwrap().to_owned();
    assert_eq!(keyword, "buero-hafen");

    post.deed("label", &[&id], "inbox", &format!("+{keyword}"));
    assert_eq!(post.subjects(&format!("/?in=label:{keyword}")), ["Boat"]);
    post.put(
        &format!("/labels/{keyword}"),
        json!({"name": "Harbour", "colour": "red"}),
    );
    let page = post.page("/");
    assert_eq!(page["frame"]["labels"][0]["name"], "Harbour");
    assert_eq!(page["list"]["rows"][0]["labels"][0], json!(keyword));

    post.delete(&format!("/labels/{keyword}"));
    let page = post.page("/");
    assert_eq!(page["frame"]["labels"], json!([]));
    assert_eq!(page["list"]["rows"][0]["labels"], json!([]));
}

#[test]
fn several_labels_change_in_one_step_and_are_undone_in_one() {
    let mut post = Post::start();
    let boat = post.arrive("lena@example.com", "Boat", "Text");
    let pier = post.arrive("tom@example.com", "Pier", "Text");
    for name in ["Trips", "Harbour", "Bills"] {
        post.ask("/labels", json!({"name": name, "colour": "blue"}));
    }
    post.deed("label", &[&boat], "inbox", "+trips");
    let labels = |post: &mut Post, subject: &str| {
        let row = post.row("/", subject);
        let given = row["labels"].as_array().unwrap().iter();
        let mut held: Vec<String> = given.map(|one| one.as_str().unwrap().to_owned()).collect();
        held.sort();
        held
    };

    let undo = post.deed("label", &[&boat, &pier], "inbox", "+harbour +bills -trips");
    assert_eq!(labels(&mut post, "Boat"), ["bills", "harbour"]);
    assert_eq!(labels(&mut post, "Pier"), ["bills", "harbour"]);

    post.post("/undo", undo);
    assert_eq!(labels(&mut post, "Boat"), ["trips"]);
    assert!(labels(&mut post, "Pier").is_empty());
}

#[test]
fn a_label_name_is_used_once() {
    let mut post = Post::start();
    post.ask("/labels", json!({"name": "Trips", "colour": "blue"}));

    let again = post.post("/labels", json!({"name": "trips", "colour": "blue"}));

    assert_eq!(refused(again), "A label with this name exists.");
}

#[test]
fn folders_are_made_filled_renamed_and_deleted() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    let folder = post.ask("/folders", json!({"name": "Harbour"}));
    let folder = folder["id"].as_str().unwrap().to_owned();

    post.deed("move", &[&id], "inbox", &folder);
    assert_eq!(post.subjects(&format!("/?in=folder:{folder}")), ["Boat"]);
    assert!(post.subjects("/").is_empty());
    post.put(&format!("/folders/{folder}"), json!({"name": "Port"}));
    assert!(
        post.page("/")["frame"]["folders"]
            .to_string()
            .contains("Port")
    );
    post.delete(&format!("/folders/{folder}"));

    assert_eq!(
        post.page(&format!("/?in=folder:{folder}"))["place"],
        "inbox"
    );
}

#[test]
fn a_muted_conversation_stays_out_of_the_inbox() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");

    let undo = post.deed("mute", &[&id], "inbox", "");

    assert!(post.subjects("/").is_empty());
    assert_eq!(post.row("/?in=all", "Boat")["muted"], true);
    post.post("/undo", undo);
    assert_eq!(post.row("/", "Boat")["muted"], false);
}

#[test]
fn everything_that_matches_is_changed_at_once() {
    let mut post = Post::start();
    for number in 0..130 {
        post.arrive("lena@example.com", &format!("Note {number}"), "Text");
    }

    let first = post.ask("/everything", json!({"act": "read", "place": "inbox"}));
    let after = first["next"].clone();
    let second = post.ask(
        "/everything",
        json!({"act": "read", "place": "inbox", "after": after}),
    );

    assert_eq!(
        (&first["changed"], &second["changed"]),
        (&json!(100), &json!(30))
    );
    assert_eq!(post.app.badge().unwrap(), 0);
}

#[test]
fn an_unknown_action_is_refused() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    let deed = json!({"act": "explode", "talks": [id]});
    assert_eq!(refused(post.post("/do", deed)), "unknown action");
    let none = json!({"act": "archive", "talks": []});
    assert_eq!(
        refused(post.post("/do", none)),
        "Choose 1 to 500 conversations."
    );
}

#[test]
fn several_actions_are_taken_back_one_after_another() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    let starred = post.deed("star", &[&id], "inbox", "");
    let archived = post.deed("archive", &[&id], "inbox", "");
    let deleted = post.deed("trash", &[&id], "all", "");
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);

    post.post("/undo", deleted);
    assert_eq!(post.subjects("/?in=trash"), Vec::<String>::new());
    assert_eq!(post.subjects("/?in=all"), ["Boat"]);
    post.post("/undo", archived);
    assert_eq!(post.row("/", "Boat")["starred"], true);
    post.post("/undo", starred);
    assert_eq!(post.row("/", "Boat")["starred"], false);
}

#[test]
fn a_star_and_unread_reach_every_chosen_conversation() {
    let mut post = Post::start();
    let first = post.arrive("lena@example.com", "Boat", "Text");
    let second = post.arrive("mia@example.com", "Sail", "Text");
    let both = [first.as_str(), second.as_str()];
    post.deed("read", &both, "inbox", "");

    let starred = post.deed("star", &both, "inbox", "");
    post.deed("unread", &both, "inbox", "");

    for subject in ["Boat", "Sail"] {
        let row = post.row("/", subject);
        assert_eq!(
            (&row["unread"], &row["starred"]),
            (&json!(true), &json!(true))
        );
    }
    post.post("/undo", starred);
    assert!(post.subjects("/?in=starred").is_empty());
}

#[test]
fn a_draft_can_be_starred() {
    let mut post = Post::start();
    let written = crate::kit::letter("a", "lena@example.com", "Boat", "Text");
    post.ask("/drafts", written);
    let talk = post.row("/?in=drafts", "Boat")["id"].clone();
    post.deed("star", &[talk.as_str().unwrap()], "drafts", "");
    assert_eq!(post.row("/?in=drafts", "Boat")["starred"], true);
}
