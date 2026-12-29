use acloud::blobs;
use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;

use mail::store::{self, Placed, Turn};

use super::kit::{Post, letter};
use super::leftovers::{filled, left_of};

const HANDLERS: [&str; 3] = [
    include_str!("../src/screens.rs"),
    include_str!("../src/upkeep.rs"),
    include_str!("../src/writing.rs"),
];

fn routes() -> Vec<(Method, String)> {
    let mut found = Vec::new();
    for line in HANDLERS.iter().flat_map(|source| source.lines()) {
        let line = line.trim();
        let methods = [
            ("#[get(\"", Method::Get),
            ("#[post(\"", Method::Post),
            ("#[put(\"", Method::Put),
            ("#[delete(\"", Method::Delete),
        ];
        for (start, method) in methods {
            let path = line
                .strip_prefix(start)
                .and_then(|rest| rest.split('"').next());
            found.extend(path.map(|path| (method, path.to_owned())));
        }
    }
    found
}

#[test]
fn every_page_request_asks_whose_mailbox_it_is() {
    let asked: usize = HANDLERS
        .iter()
        .map(|source| source.matches("whose.owner()?").count())
        .sum();
    assert!(routes().len() > 40);
    assert_eq!(asked, routes().len());
}

#[test]
fn nobody_else_gets_anything_from_a_connected_mailbox() {
    let mut post = Post::start_connected();
    let id = filled(&mut post);
    let mailbox = post.whose.unwrap();
    post.ben();
    for (method, path) in routes() {
        let path = path.replace("{id}", &id);
        let answer = post
            .app
            .visit(method, &format!("{path}?box={mailbox}"), &json!({}));
        assert!(
            matches!(answer, Answer::NotFound | Answer::Invalid(_)),
            "{method:?} {path} answered {answer:?}"
        );
    }
    for wrong in ["999", "x", "1:2", "-1"] {
        let path = format!("/?box={wrong}");
        let answer = post.ada().app.visit(Method::Get, &path, &json!({}));
        assert_eq!(answer, Answer::NotFound, "{path}");
    }
}

#[test]
fn a_connected_mailbox_and_the_own_one_do_not_mix() {
    let mut post = Post::start_connected();
    let mailbox = post.whose;
    let foreign = filled(&mut post);
    post.arrive("lena@example.com", "Seen there", "Text");
    post.whose = None;
    let own = post.arrive("lena@example.com", "Boat", "The harbour at home");
    post.learn();

    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(post.page(&format!("/?open={foreign}"))["gone"], true);
    assert_eq!(post.subjects("/?in=all&q=harbour"), ["Boat"]);
    assert_eq!(post.page("/")["frame"]["labels"], json!([]));
    post.deed("trash", &[&foreign], "inbox", "");
    assert_eq!(post.app.badge().unwrap(), 2);

    post.whose = mailbox;
    assert_eq!(post.subjects("/"), ["Seen there"]);
    assert_eq!(post.page(&format!("/?open={own}"))["gone"], true);
    assert_eq!(post.subjects("/?in=snoozed"), ["Boat"]);
    assert!(post.subjects("/?in=trash").is_empty());
}

#[test]
fn a_hit_of_the_search_opens_in_its_mailbox() {
    let mut post = Post::start_connected();
    filled(&mut post);
    let mailbox = post.whose.unwrap();
    let held = post.app.stand_ins();
    let (id, entry) = held.search.iter().next().unwrap();
    let (id, path) = (id.clone(), entry.path.clone());
    assert!(path.starts_with(&format!("/?box={mailbox}&in=all&open=")));
    assert!(held.finds("1", &id));
    assert!(!held.finds("2", &id));
}

#[test]
fn nothing_leaves_a_connected_mailbox_through_our_own_server() {
    let mut post = Post::start_connected();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    for to in ["lena@example.com", "2@example.org"] {
        post.ask("/send", letter(to, to, "Hello", "Hi"));
    }
    post.deliver_all();
    let away = json!({"enabled": true, "subject": "Away", "text": "Monday", "start": null, "end": null, "known": false});
    post.put("/absence", away);
    post.arrive("tom@example.com", "Trip", "Text");
    let passing = json!({"person": post.owner(), "letter": id.parse::<i64>().unwrap(), "to": "tom@example.com", "german": false});
    post.app.run_job("forward", &passing.to_string()).unwrap();
    post.app.run_jobs().unwrap();

    let gone = "SELECT (SELECT count(*) FROM errand), (SELECT count(*) FROM parcel)";
    let gone = post.app.run(|| statement(gone).one::<(i64, i64)>());
    assert_eq!(gone.unwrap(), Some((0, 2)));
    post.whose = None;
    assert!(post.ben().subjects("/").is_empty());
}

#[test]
fn an_assistant_has_no_way_into_a_connected_mailbox() {
    let mut post = Post::start_connected();
    filled(&mut post);
    for name in ["search", "list", "open", "read"] {
        assert!(post.app.tool(name, &json!({"box": post.whose})).is_err());
    }
}

#[test]
fn a_connected_mailbox_goes_with_its_person() {
    let mut post = Post::start_connected();
    filled(&mut post);
    let connected = post.owner();
    post.whose = None;
    filled(&mut post);
    assert!(left_of(&mut post, &connected).len() > 10);

    let nobody = acloud::farewell::GivenTo::Nobody;
    post.app.stand_ins().remove_person("1", nobody);
    post.app.deliver(PERSON_REMOVED, "1").unwrap();
    post.app.run_jobs().unwrap();

    assert_eq!(left_of(&mut post, &connected), [""; 0]);
    assert_eq!(left_of(&mut post, "1"), [""; 0]);
    assert!(post.app.stand_ins().search.is_empty());
}

#[test]
fn a_sent_mail_brought_in_joins_its_conversation() {
    let mut post = Post::start_connected();
    let owner = post.owner();
    let raw = "From: <1@example.org>\r\nTo: <service@example.net>\r\nSubject: Re: Boat\r\n\
        Message-ID: <own@example.org>\r\n\r\nWe shall.\r\n";
    let stored = post.app.run(|| {
        let blob = blobs::store("message.eml", "message/rfc822", raw.as_bytes())?;
        let placed = Placed {
            folder: store::of_kind(&owner, store::SENT)?.id.into(),
            seen: true,
            ..Placed::default()
        };
        store::add(&Turn::take(&owner)?, &store::prepare(blob)?, &placed)
    });
    assert!(stored.unwrap().is_some());
    let answer = "service@example.net>\r\nIn-Reply-To: <own@example.org";
    let id = post.arrive(answer, "Re: Boat", "Gladly.");
    post.learn();

    let row = post.row("/", "Re: Boat");
    assert_eq!(row["count"], 2);
    let talk = row["id"].as_str().unwrap().to_owned();
    let open = post.page(&format!("/?open={talk}"))["open"].clone();
    assert_eq!(open["messages"][0]["mine"], true);
    assert_eq!(open["messages"][1]["id"], id.as_str());
    assert_eq!(post.page("/?in=sent")["list"]["rows"][0]["count"], 2);
}
