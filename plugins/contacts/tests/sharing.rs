use crate::kit::{Kit, Right, card};
use acloud::pages::Answer;
use acloud::serde_json::json;

const GONE: &str = "This contact is gone, or you may not change it any more";

fn refused() -> Answer {
    Answer::Invalid(vec![(String::new(), GONE.to_owned())])
}

#[test]
fn nobody_sees_the_contacts_of_others() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    kit.ben();
    assert!(kit.names("/").is_empty());
    let path = format!("/c/{id}");
    assert!(kit.is_gone(&path));
    assert_eq!(kit.get(&format!("{path}/history")), Answer::NotFound);
    assert_eq!(kit.put(&path, json!({"patch": {"job": "x"}})), refused());
    let answer = kit.post("/delete", json!({"ids": [id]}));
    let unknown = kit.post("/delete", json!({"ids": [999_999]}));
    assert_eq!((answer, unknown), (Answer::Denied, Answer::Denied));
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    assert_eq!(kit.person(id)["fields"]["job"], "");
}

#[test]
fn a_viewer_reads_and_changes_nothing() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    let book = kit.book();
    kit.share(&book, "2", Right::View);
    kit.ben();
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    let seen = kit.id("Ida Lund");
    assert_eq!(seen, id);
    assert_eq!(kit.person(seen)["can_write"], false);
    let path = format!("/c/{seen}");
    assert_eq!(kit.put(&path, json!({"patch": {"job": "x"}})), refused());
    for (path, input) in [
        ("/delete", json!({"ids": [seen]})),
        ("/move", json!({"ids": [seen], "book": ""})),
    ] {
        assert_eq!(kit.post(path, input), Answer::Denied, "{path}");
    }
    assert_eq!(
        kit.put("/star", json!({"ids": [seen], "on": true})),
        Answer::Denied
    );
    assert_eq!(kit.get(&format!("{path}/edit")), Answer::Redirect(path));
    assert_eq!(kit.ada().person(id)["fields"]["job"], "");
}

#[test]
fn an_editor_changes_and_a_revoked_right_ends_at_once() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund"}));
    let book = kit.book();
    let share = kit.share(&book, "2", Right::Edit);
    kit.ben();
    let seen = kit.id("Ida Lund");
    let path = format!("/c/{seen}");
    assert_eq!(
        kit.put(&path, json!({"patch": {"job": "Pilot"}})),
        Answer::Done
    );
    let grant = json!({"kind": "user", "party": "3", "role": "view"});
    assert_eq!(
        kit.post(&format!("/books/{book}/shares"), grant),
        Answer::Denied
    );
    kit.ada();
    let event = kit.props("/history")["deeds"]["rows"][0].clone();
    assert_eq!(
        (&event["who"], &event["mine"], &event["action"]),
        (&json!("Ben Cole"), &json!(false), &json!("changed"))
    );
    let own = kit.id("Ida Lund");
    let first = kit.data(&format!("/c/{own}/history"));
    assert_eq!(first["rows"][0]["who"], "Ben Cole");
    kit.delete(&format!("/books/{book}/shares/{share}"), json!({}));
    kit.ben();
    assert!(kit.is_gone(&path));
    assert_eq!(kit.get(&format!("/?book={book}")), kit.get("/"));
    assert!(kit.names("/").is_empty());
    assert!(kit.names("/?q=Lund").is_empty());
    assert_eq!(kit.props("/history")["deeds"]["total"], 0);
}

#[test]
fn private_cards_stay_with_their_owner() {
    let mut kit = Kit::start();
    kit.phone_adds("p1", &card("p1", "Ida Lund", "CLASS:PRIVATE"));
    kit.phone_adds("p2", &card("p2", "Ben Cole", ""));
    let book = kit.book();
    kit.share(&book, "2", Right::Edit);
    assert_eq!(kit.names("/").len(), 2);
    assert_eq!(kit.ben().names("/"), ["Ben Cole"]);
}

#[test]
fn address_books_are_made_shared_with_a_group_and_deleted() {
    let mut kit = Kit::start();
    assert_eq!(kit.post("/books", json!({"name": "Harbour"})), Answer::Done);
    let books = kit.props("/books")["frame"]["books"].clone();
    let book = books
        .as_array()
        .and_then(|all| all.iter().find(|one| one["name"] == "Harbour"));
    let id = book.expect("the book")["id"]
        .as_str()
        .expect("an id")
        .to_owned();
    let grant = json!({"kind": "group", "party": "20", "role": "edit"});
    assert_eq!(
        kit.post(&format!("/books/{id}/shares"), grant),
        Answer::Done
    );
    kit.create_in(&id, json!({"name": "Ida Lund"}));
    assert_eq!(kit.ben().names("/"), ["Ida Lund"]);
    kit.create_in(&id, json!({"name": "Mia Moor"}));
    assert_eq!(
        kit.delete(&format!("/books/{id}"), json!({"name": "Harbour"})),
        Answer::Denied
    );
    let alone = kit.post(&format!("/books/{id}/leave"), json!({}));
    assert!(crate::kit::is_refused(&alone));
    kit.ada();
    assert_eq!(kit.names(&format!("/?book={id}")), ["Ida Lund", "Mia Moor"]);
    let wrong = kit.delete(&format!("/books/{id}"), json!({"name": "harbor"}));
    assert!(crate::kit::is_refused(&wrong));
    assert_eq!(
        kit.delete(&format!("/books/{id}"), json!({"name": "Harbour"})),
        Answer::Done
    );
    assert!(kit.names("/").is_empty());
}

#[test]
fn contacts_move_between_books_and_back() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund", "notes": "oboe"}));
    kit.post("/books", json!({"name": "Harbour"}));
    let books = kit.props("/books")["frame"]["books"].clone();
    let target = books[1]["id"].as_str().expect("an id").to_owned();
    assert_eq!(
        kit.post("/move", json!({"ids": [id], "book": target})),
        Answer::Done
    );
    assert_eq!(kit.names(&format!("/?book={target}")), ["Ida Lund"]);
    assert_eq!(kit.names("/").len(), 1);
    let step = kit.props("/")["frame"]["undo"].clone();
    assert_eq!(
        (&step["action"], &step["count"]),
        (&json!("moved"), &json!(1))
    );
    kit.post("/undo", json!({"step": step["step"]}));
    assert!(kit.names(&format!("/?book={target}")).is_empty());
    let id = kit.id("Ida Lund");
    kit.post("/move", json!({"ids": [id], "book": target, "copy": true}));
    assert_eq!(kit.names("/").len(), 2);
}

#[test]
fn a_link_leads_each_person_to_their_own_copy() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    let link = kit.person(id)["reference"]
        .as_str()
        .expect("a link")
        .to_owned();
    assert_eq!(kit.get(&link), Answer::Redirect(format!("/c/{id}")));
    assert!(kit.ben().is_gone(&link));
    let book = kit.ada().book();
    kit.share(&book, "2", Right::View);
    assert!(matches!(kit.ben().get(&link), Answer::Redirect(_)));
}

#[test]
fn people_and_groups_are_found_without_oneself() {
    let mut kit = Kit::start();
    let found = kit.data("/parties?q=b");
    let names: Vec<_> = found
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| one["name"].clone())
        .collect();
    assert!(names.contains(&json!("Ben Cole")) && !names.contains(&json!("Ada Berg")));
}

#[test]
fn a_link_outlives_a_move_and_an_undone_deletion() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    let link = kit.person(id)["reference"].clone();
    let link = link.as_str().expect("a link");
    kit.post("/delete", json!({"ids": [id]}));
    assert!(kit.is_gone(link));
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    kit.post("/undo", json!({"step": step}));
    let back = kit.id("Ida Lund");
    assert_eq!(kit.get(link), Answer::Redirect(format!("/c/{back}")));
    kit.post("/books", json!({"name": "Harbour"}));
    let books = kit.props("/books")["frame"]["books"].clone();
    kit.post("/move", json!({"ids": [back], "book": books[1]["id"]}));
    let moved = kit.id("Ida Lund");
    assert_eq!(kit.get(link), Answer::Redirect(format!("/c/{moved}")));
}

#[test]
fn a_contact_made_private_on_a_phone_leaves_the_others_and_comes_back() {
    let mut kit = Kit::start();
    let phone = "TEL:+49 40 5550101";
    kit.phone_adds("p1", &card("p1", "Ida Lund", phone));
    let book = kit.book();
    kit.share(&book, "2", Right::Edit);
    let id = kit.ben().id("Ida Lund");
    let hide = |text: &str| Some(text.replace("END:", "CLASS:PRIVATE\r\nEND:"));
    kit.ada().phone_changes("p1", hide);
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    assert_eq!(kit.props("/")["frame"]["total"], 1);
    assert_eq!(kit.data(&format!("/c/{id}/history"))["total"], 2);
    assert!(kit.ben().names("/").is_empty());
    assert_eq!(kit.props("/")["frame"]["total"], 0);
    assert!(kit.is_gone(&format!("/c/{id}")));
    let seen = kit.props("/history")["deeds"]["rows"].clone();
    assert_eq!(seen.as_array().map(Vec::len), Some(1));
    assert_eq!(seen[0]["who"], "Ada Berg");
    let show = |text: &str| Some(text.replace("CLASS:PRIVATE\r\n", ""));
    kit.ada().phone_changes("p1", show);
    assert_eq!(kit.ben().id("Ida Lund"), id);
    assert_eq!(kit.props("/")["frame"]["total"], 1);
}

#[test]
fn a_private_contact_of_somebody_else_answers_like_an_unknown_one_and_stops_nothing() {
    let mut kit = Kit::start();
    let open = kit.create(json!({"name": "Ida Lund"}));
    kit.phone_adds("p1", &card("p1", "Tom Hush", "CLASS:PRIVATE"));
    let hidden = kit.id("Tom Hush");
    let book = kit.book();
    kit.share(&book, "2", Right::Edit);
    kit.ben();
    for (path, more) in [("/delete", json!({})), ("/star", json!({"on": true}))] {
        let mut asked = |id: i64| {
            let mut input = more.clone();
            input["ids"] = json!([id]);
            match path {
                "/star" => kit.put(path, input),
                _ => kit.post(path, input),
            }
        };
        assert_eq!(asked(hidden), asked(999_999), "{path}");
    }
    kit.put("/star", json!({"ids": [hidden, open], "on": true}));
    assert_eq!(kit.person(open)["fields"]["starred"], true);
    kit.ada();
    assert_eq!(kit.person(hidden)["fields"]["starred"], false);
    kit.post("/delete", json!({"ids": [hidden]}));
    let trace = kit.props("/bin")["events"]["rows"][0]["id"].clone();
    let foreign = kit.ben().post("/restore", json!({"ids": [trace]}));
    assert_eq!(foreign, kit.post("/restore", json!({"ids": [999_999]})));
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
}
