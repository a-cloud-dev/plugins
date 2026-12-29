use crate::kit::{Post, letter, refused};
use acloud::serde_json::json;

fn filled() -> Post {
    let mut post = Post::start();
    let long = "x ".repeat(150);
    post.arrive(
        "lena@example.com",
        "Boat keys",
        &format!("{long} the shed behind the lighthouse"),
    );
    let map = [("island-map.pdf", "application/pdf", &[0; 100][..])];
    post.arrive_with("tom@example.com", "Trip map", "See the picture", &map);
    post.arrive("tom@example.com", "Lunch", "Soup at noon");
    post.page("/");
    post.learn();
    post
}

fn asked(post: &mut Post, query: &str) -> Vec<String> {
    let query = query
        .replace(' ', "%20")
        .replace('"', "%22")
        .replace('+', "%2B");
    let mut found = post.subjects(&format!("/?q={query}"));
    found.sort();
    found
}

#[test]
fn words_inside_a_message_are_found() {
    let mut post = filled();
    assert_eq!(asked(&mut post, "lighthouse"), ["Boat keys"]);
    assert_eq!(asked(&mut post, "lighthouse lena"), ["Boat keys"]);
    assert_eq!(
        asked(&mut post, "lighthouse from:tom"),
        Vec::<String>::new()
    );
}

#[test]
fn a_word_of_the_text_and_a_receiver_find_a_sent_mail_together() {
    let mut post = Post::start();
    let long = format!(
        "{} The marigold stands on the quay.",
        "Dear all. ".repeat(60)
    );
    let sent = letter("k1", "lena@example.com", "Flowers", &long);
    post.ask("/send", sent);
    post.deliver_all();
    post.learn();

    assert_eq!(asked(&mut post, "marigold lena"), ["Flowers"]);
    assert_eq!(asked(&mut post, "marigold tom"), Vec::<String>::new());
    assert_eq!(asked(&mut post, "marigold OR tom"), ["Flowers"]);
}

#[test]
fn a_long_result_goes_on_where_it_stopped() {
    let mut post = Post::start();
    for number in 0..70 {
        let subject = format!("Boat {number}");
        post.arrive("lena@example.com", &subject, "At the quay.");
    }
    let first = post.page("/?q=subject%3Aboat")["list"].clone();
    let next = first["next"].as_str().expect("there is more").to_owned();
    let second = Post::told(post.get(&format!("/more?q=subject%3Aboat&after={next}")));
    let mut found: Vec<String> = [&first, &second]
        .iter()
        .flat_map(|list| list["rows"].as_array().expect("rows"))
        .map(|row| row["id"].to_string())
        .collect();
    assert_eq!(found.len(), 70);
    found.sort();
    found.dedup();
    assert_eq!(found.len(), 70);
    assert!(second["next"].is_null());
}

fn many_that_say(word: &str) -> Post {
    let mut post = Post::start();
    let deep = format!("{} {word}", "x ".repeat(150));
    for number in 0..51 {
        let words = if number < 3 { "quay" } else { "" };
        post.arrive(
            "lena@example.com",
            &format!("Boat {number}"),
            &format!("{deep} {words}"),
        );
    }
    post.page("/");
    post
}

fn walked(post: &mut Post, query: &str) -> Vec<String> {
    let mut list = post.page(&format!("/?q={query}"))["list"].clone();
    let mut found = Vec::new();
    loop {
        let rows = list["rows"].as_array().expect("rows");
        found.extend(
            rows.iter()
                .map(|row| row["subject"].as_str().unwrap().to_owned()),
        );
        let Some(next) = list["next"].as_str() else {
            return found;
        };
        let next = next.replace('+', "%2B").replace('=', "%3D");
        list = Post::told(post.get(&format!("/more?q={query}&after={next}")));
    }
}

fn swept(post: &mut Post, query: &str) -> u64 {
    let mut changed = 0;
    let mut after = json!(null);
    loop {
        let input = json!({"act": "trash", "place": "inbox", "q": query, "after": after});
        let done = post.ask("/everything", input);
        changed += done["changed"].as_u64().unwrap();
        after = done["next"].clone();
        if after.is_null() {
            return changed;
        }
    }
}

fn every_second(word: &str) -> (Post, Vec<String>, Vec<String>) {
    let mut post = Post::start();
    let deep = "x ".repeat(150);
    let (mut with, mut without) = (Vec::new(), Vec::new());
    for number in (0..130).rev() {
        let subject = format!("Boat {number}");
        let is_with = number % 2 == 0;
        let last = if is_with { word } else { "quay" };
        post.arrive("lena@example.com", &subject, &format!("{deep} {last}"));
        if is_with { &mut with } else { &mut without }.push(subject);
    }
    with.reverse();
    without.reverse();
    post.page("/");
    post.learn();
    (post, with, without)
}

#[test]
fn a_word_of_many_mails_finds_them_all_the_newest_first() {
    let (mut post, with, _) = every_second("marigold");
    assert_eq!(walked(&mut post, "marigold"), with);
    assert_eq!(walked(&mut post, "from%3Alena%20marigold%20-harbour"), with);
}

#[test]
fn a_word_beside_others_and_either_of_two_find_them_all() {
    let (mut post, with, without) = every_second("marigold");
    let mut either = walked(&mut post, "marigold%20OR%20quay");
    either.sort();
    let mut all = [with, without].concat();
    all.sort();
    assert_eq!(either, all);
    assert!(walked(&mut post, "marigold%20quay").is_empty());
}

#[test]
fn mails_with_an_excluded_word_are_neither_shown_nor_touched() {
    let (mut post, with, without) = every_second("marigold");
    assert_eq!(walked(&mut post, "from%3Alena%20-marigold"), without);
    assert_eq!(swept(&mut post, "from:lena -marigold"), 65);
    assert_eq!(walked(&mut post, "from%3Alena"), with);
}

#[test]
fn a_word_glued_to_others_counts_as_said() {
    let mut post = Post::start();
    let deep = "x ".repeat(150);
    let file = [("Glider_hangar.pdf", "application/pdf", &[0; 100][..])];
    post.arrive_with("lena@example.com", "Plan", "See the file", &file);
    let texts = [
        ("Link", "https://example.com/hangar?a=1"),
        ("File", "Glider_hangar.pdf"),
        ("Other", "nothing of it"),
    ];
    for (subject, last) in texts {
        post.arrive("lena@example.com", subject, &format!("{deep} {last}"));
    }
    post.page("/");
    post.learn();
    assert_eq!(asked(&mut post, "hangar"), ["File", "Link", "Plan"]);
    assert_eq!(asked(&mut post, "from:lena -hangar"), ["Other"]);
    assert_eq!(swept(&mut post, "from:lena -hangar"), 1);
}

#[test]
fn a_conversation_with_two_hits_stands_once_at_the_newer_one() {
    let (mut post, _, _) = every_second("marigold");
    post.arrive("lena@example.com", "Re: Boat 0", "marigold again");
    post.learn();
    let row = post.row("/?q=marigold", "Boat 0");
    assert_eq!(row["count"], 2);
    let found = walked(&mut post, "marigold");
    assert_eq!(found[0], "Boat 0");
    assert_eq!(found.iter().filter(|one| *one == "Boat 0").count(), 1);
    assert_eq!(found.len(), 65);
}

#[test]
fn a_filter_leaves_older_mail_with_an_excluded_word_alone() {
    let mut post = many_that_say("marigold");
    post.learn();
    let filter = json!({
        "conditions": {"from": "lena", "without": "marigold"},
        "actions": {"trash": true},
    });
    let id = post.ask("/filters", filter);
    let done = post.ask(&format!("/filters/{id}/apply"), json!({}));
    assert_eq!(done["changed"], 0);
    assert!(post.subjects("/?in=trash").is_empty());
}

#[test]
fn an_excluded_word_at_the_end_of_a_long_mail_keeps_it() {
    let mut post = Post::start();
    let long = "quay ".repeat(5000);
    post.arrive("lena@example.com", "Long", &format!("{long} marigold"));
    post.arrive("lena@example.com", "Long too", &long);
    post.page("/");
    post.learn();
    assert_eq!(asked(&mut post, "from:lena -marigold"), ["Long too"]);
    assert_eq!(swept(&mut post, "from:lena -marigold"), 1);
    assert_eq!(post.subjects("/?in=trash"), ["Long too"]);
}

#[test]
fn a_file_name_that_is_excluded_keeps_its_mails() {
    let mut post = Post::start();
    let plan = [("plan.pdf", "application/pdf", &[0; 100][..])];
    for number in 0..45 {
        let subject = format!("Boat {number}");
        post.arrive_with("lena@example.com", &subject, "See the file", &plan);
    }
    post.arrive("lena@example.com", "Lunch", "Soup");
    post.page("/");
    post.learn();
    assert_eq!(swept(&mut post, "from:lena -filename:plan"), 1);
    assert_eq!(post.subjects("/?in=trash"), ["Lunch"]);
}

#[test]
fn nothing_is_done_to_all_but_an_excluded_word_while_mail_is_unread_by_the_search() {
    let mut post = many_that_say("marigold");
    let all = json!({"act": "trash", "place": "inbox", "q": "from:lena -quay"});
    let said = refused(post.post("/everything", all));
    assert!(said.contains("excluded words"), "{said}");
    assert!(post.subjects("/?in=trash").is_empty());
}

#[test]
fn words_inside_a_text_attachment_are_found() {
    let mut post = Post::start();
    let seats = [("seats.csv", "text/csv", &b"row;name\nA;Marigold"[..])];
    post.arrive_with("lena@example.com", "Seats", "See the list.", &seats);
    post.arrive("tom@example.com", "Lunch", "At noon.");
    post.learn();

    assert_eq!(asked(&mut post, "marigold"), ["Seats"]);
    assert_eq!(asked(&mut post, "marigold from:tom"), Vec::<String>::new());
}

const LEASE: &[u8] = b"1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj \
        2 0 obj << /Type /Pages /Kids [3 0 R] /Resources << /Font << /F 4 0 R >> >> >> endobj \
        3 0 obj << /Type /Page /Contents 5 0 R >> endobj \
        4 0 obj << /Type /Font /Subtype /Type1 >> endobj \
        5 0 obj << /Length 1 >> stream\nBT /F 9 Tf (Marigold quay) Tj ET\nendstream endobj";

#[test]
fn nothing_is_done_to_all_while_a_document_waits_to_be_read() {
    let mut post = Post::start();
    let files = [("lease.pdf", "application/pdf", LEASE)];
    post.arrive_with("lena@example.com", "Lease", "See the file", &files);
    post.arrive("lena@example.com", "Lunch", "Soup");
    post.page("/");
    post.learn();
    let all = json!({"act": "trash", "place": "inbox", "q": "from:lena -marigold"});
    let said = refused(post.post("/everything", all));
    assert!(said.contains("excluded words"), "{said}");
    post.app.run_jobs().expect("the lease is read");
    assert_eq!(swept(&mut post, "from:lena -marigold"), 1);
    assert_eq!(post.subjects("/?in=trash"), ["Lunch"]);
}

#[test]
fn words_inside_a_document_are_found_once_it_was_read() {
    let mut post = Post::start();
    let files = [("lease.pdf", "application/pdf", LEASE)];
    let id = post.arrive_with("lena@example.com", "Lease", "See inside.", &files);
    post.learn();
    assert_eq!(asked(&mut post, "marigold"), Vec::<String>::new());
    post.app.run_jobs().expect("the lease is read");
    assert_eq!(asked(&mut post, "marigold"), ["Lease"]);

    let row = post.row("/", "Lease")["id"].as_str().unwrap().to_owned();
    let open = post.page(&format!("/?open={row}"));
    assert_eq!(
        open["open"]["messages"][0]["body"]["files"][0]["readable"],
        true
    );
    let peek = post.ask("/peek", json!({"message": id, "index": 0}));
    assert_eq!(peek["text"], "Marigold quay");
}

#[test]
fn operators_narrow_the_search() {
    let mut post = filled();
    assert_eq!(asked(&mut post, "from:tom"), ["Lunch", "Trip map"]);
    assert_eq!(asked(&mut post, "from:tom -subject:lunch"), ["Trip map"]);
    assert_eq!(asked(&mut post, "has:attachment"), ["Trip map"]);
    assert_eq!(asked(&mut post, "filename:pdf"), ["Trip map"]);
    assert_eq!(
        asked(&mut post, "subject:(lunch OR keys)"),
        ["Boat keys", "Lunch"]
    );
    assert_eq!(
        asked(&mut post, "{from:lena subject:lunch}"),
        ["Boat keys", "Lunch"]
    );
    assert_eq!(asked(&mut post, "\"soup at noon\""), ["Lunch"]);
    assert_eq!(asked(&mut post, "newer_than:1d is:unread").len(), 3);
    assert_eq!(asked(&mut post, "older_than:1d"), Vec::<String>::new());
}

#[test]
fn places_are_searched_when_named() {
    let mut post = filled();
    let row = post.row("/", "Lunch");
    post.deed("trash", &[row["id"].as_str().unwrap()], "inbox", "");
    assert_eq!(asked(&mut post, "from:tom"), ["Trip map"]);
    assert_eq!(asked(&mut post, "from:tom in:trash"), ["Lunch"]);
    assert_eq!(
        asked(&mut post, "from:tom in:anywhere"),
        ["Lunch", "Trip map"]
    );
}

#[test]
fn others_find_nothing_of_it() {
    let mut post = filled();
    post.ben().page("/");
    assert_eq!(asked(&mut post, "lighthouse"), Vec::<String>::new());
    let entry = post.app.stand_ins().search.keys().next().unwrap().clone();
    assert!(post.app.stand_ins().finds("1", &entry));
    assert!(!post.app.stand_ins().finds("2", &entry));
}

#[test]
fn what_was_deleted_for_good_is_forgotten() {
    let mut post = filled();
    let row = post.row("/", "Boat keys");
    let id = row["id"].as_str().unwrap().to_owned();
    post.deed("trash", &[&id], "inbox", "");
    post.deed("delete", &[&id], "trash", "");
    assert!(!post.app.stand_ins().search.contains_key(&id));
}

#[test]
fn new_mail_is_learned_later() {
    let mut post = filled();
    post.arrive(
        "lena@example.com",
        "Rope",
        &format!("{} blue anchor", "y ".repeat(150)),
    );
    assert_eq!(asked(&mut post, "anchor"), Vec::<String>::new());
    post.ask("/index", json!({}));
    assert_eq!(asked(&mut post, "anchor"), ["Rope"]);
}

#[test]
fn earlier_searches_are_kept_for_their_person_only() {
    let mut post = Post::start();
    for words in ["boat", "from:lena", " boat ", ""] {
        post.ask("/searched", json!({ "words": words }));
    }
    assert_eq!(post.page("/")["searched"], json!(["boat", "from:lena"]));
    assert_eq!(post.ben().page("/")["searched"], json!([]));

    post.ada();
    for number in 0..12 {
        post.ask("/searched", json!({ "words": format!("trip {number}") }));
    }
    let kept = post.page("/")["searched"].clone();
    assert_eq!(kept.as_array().map(Vec::len), Some(10));
    assert_eq!(kept[0], "trip 11");

    post.delete("/searched");
    assert_eq!(post.page("/")["searched"], json!([]));
}

#[test]
fn a_hit_names_the_messages_that_hold_the_words() {
    let mut post = Post::start();
    let first = post.arrive("lena@example.com", "Regatta", "Meet at the lighthouse");
    post.arrive("lena@example.com", "Re: Regatta", "Bring a coat");
    post.page("/");
    post.learn();

    let row = post.page("/?q=lighthouse")["list"]["rows"][0].clone();
    assert_eq!((&row["count"], &row["hits"]), (&json!(2), &json!([first])));
    assert_eq!(row["preview"], "Meet at the lighthouse");
    let plain = post.page("/")["list"]["rows"][0].clone();
    assert_eq!(plain["hits"], json!([]));
    assert_eq!(plain["preview"], "Bring a coat");
}

#[test]
fn a_result_shows_the_mail_that_says_the_words_at_its_start() {
    let mut post = Post::start();
    let first = post.arrive("lena@example.com", "Regatta", "Meet at the Lighthouse");
    let long = format!("{} lighthouse", "Bring a coat. ".repeat(40));
    let second = post.arrive("lena@example.com", "Re: Regatta", &long);
    post.page("/");
    post.learn();

    let row = post.page("/?q=lighthouse")["list"]["rows"][0].clone();
    assert_eq!(row["preview"], "Meet at the Lighthouse");
    assert_eq!(row["hits"], json!([first, second]));
}

#[test]
fn a_word_deep_in_a_mail_is_shown_where_it_stands() {
    let mut post = Post::start();
    let filling = "Bring a coat and good shoes. ".repeat(40);
    let long = format!("{filling}The lighthouse keeper opens at nine.");
    post.arrive("lena@example.com", "Regatta", &long);
    post.arrive("lena@example.com", "Lighthouse tour", &filling);
    post.page("/");
    post.learn();

    let rows = post.page("/?q=lighthouse")["list"]["rows"].clone();
    let shown = |subject: &str| {
        let row = rows.as_array().and_then(|rows| {
            let mut rows = rows.iter();
            rows.find(|row| row["subject"] == subject)
        });
        row.and_then(|row| row["preview"].as_str())
            .unwrap_or_default()
            .to_owned()
    };
    assert!(shown("Regatta").starts_with("… "));
    assert!(shown("Regatta").contains("lighthouse keeper"));
    assert!(shown("Lighthouse tour").starts_with("Bring a coat"));
}

#[test]
fn a_word_in_the_quoted_part_is_shown_where_it_stands() {
    let mut post = Post::start();
    let answer = "Yes.\n\nOn 3 May 2026, Tom wrote:\n> Is the lighthouse open?";
    post.arrive("lena@example.com", "Re: Tour", answer);
    post.page("/");
    post.learn();
    let row = post.page("/?q=from:lena@example.com%20lighthouse")["list"]["rows"][0].clone();
    let shown = row["preview"].as_str().unwrap_or_default();
    assert!(shown.contains("Is the lighthouse open?"), "{shown}");
}
