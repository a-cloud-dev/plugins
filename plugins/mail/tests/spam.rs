use super::kit::Post;
use acloud::db::statement;

#[test]
fn spam_teaches_by_sender_and_not_spam_takes_it_back() {
    let mut post = Post::start();
    let bad = post.arrive("prize@example.net", "You won", "Claim it");
    let undo = post.deed("spam", &[&bad], "inbox", "");
    post.arrive("prize@example.net", "Last reminder", "Claim it");
    post.arrive("lena@example.com", "Boat", "Text");
    post.learn();
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(post.subjects("/?in=spam").len(), 2);

    post.post("/undo", undo);
    post.arrive("prize@example.net", "Undone", "Text");
    post.learn();
    assert!(post.subjects("/").contains(&"Undone".to_owned()));

    let again = post.row("/", "Undone")["id"].as_str().unwrap().to_owned();
    post.deed("spam", &[&again], "inbox", "");
    post.deed("inbox", &[&again], "spam", "");
    post.arrive("prize@example.net", "Wanted now", "Text");
    post.learn();
    assert!(post.subjects("/").contains(&"Wanted now".to_owned()));
}

#[test]
fn spam_teaches_by_words_but_never_hides_known_people() {
    let mut post = Post::start();
    for sender in ["a", "b", "c"] {
        let address = format!("{sender}@example.net");
        let id = post.arrive(&address, "Cheap watches discount today", "Buy");
        post.deed("spam", &[&id], "inbox", "");
    }
    let letter = crate::kit::letter("k1", "lena@example.com", "Question", "Hello");
    post.post("/send", letter);
    post.deliver_all();

    post.arrive("d@example.org", "Discount: cheap watches!", "Buy");
    post.arrive("lena@example.com", "Cheap watches: discount", "Look");
    post.arrive(
        "e@example.org",
        "Repairing cheap watches with my father",
        "Hi",
    );
    post.learn();

    let shown = post.subjects("/");
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!(!shown.contains(&"Discount: cheap watches!".to_owned()));
    let mine = post.ben().subjects("/");
    assert!(mine.is_empty());
}

#[test]
fn a_sender_two_colleagues_reported_goes_to_spam_for_the_others_too() {
    let mut post = Post::start();
    let report = |post: &mut Post, person: &str, address: &str, spam: bool| {
        let text = "INSERT INTO lesson (person, message, address, words, spam) \
                    VALUES ($1, $2, $2, '', $3)";
        let row = statement(text)
            .bind(person.to_owned())
            .bind(address.to_owned())
            .bind(spam);
        post.app.run(|| row.execute()).expect("a lesson");
    };
    let all = [
        ("prize@example.net", "Prize"),
        ("once@example.net", "Once"),
        ("doubt@example.net", "Doubt"),
        ("lena@example.com", "Known"),
        ("2@example.org", "Colleague"),
    ];
    post.post(
        "/send",
        crate::kit::letter("k1", "lena@example.com", "Boat", "Hello"),
    );
    post.deliver_all();
    for (address, _) in all {
        report(&mut post, "7", address, true);
        if address != "once@example.net" {
            report(&mut post, "8", address, true);
        }
    }
    report(&mut post, "9", "doubt@example.net", false);
    for (address, subject) in all {
        post.arrive(address, subject, "Text");
    }
    post.learn();
    assert_eq!(post.subjects("/?in=spam"), ["Prize"]);
}

#[test]
fn one_click_on_a_conversation_teaches_its_words_once() {
    let mut post = Post::start();
    let first = post.arrive("a@example.net", "Harbour festival programme", "Look");
    post.arrive("a@example.net", "Re: Harbour festival programme", "Look");
    post.deed("spam", &[&first], "inbox", "");
    post.arrive("b@example.com", "Harbour festival programme", "Hello");
    post.learn();
    assert_eq!(post.subjects("/"), ["Harbour festival programme"]);
}

#[test]
fn own_answers_do_not_protect_the_words_of_spam() {
    let lena = "lena@example.com";
    let mut post = Post::start();
    post.post("/send", crate::kit::letter("k1", lena, "Boat", "Hello"));
    post.deliver_all();
    for sender in ["a", "b"] {
        let address = format!("{sender}@example.net");
        let id = post.arrive(&address, "Discount cheap watches", "Buy");
        post.deed("spam", &[&id], "inbox", "");
    }
    let id = post.arrive(lena, "Cheap watches discount", "Look");
    let mut answer = crate::kit::letter("k2", lena, "Re: Cheap watches discount", "No");
    answer["quote"] = acloud::serde_json::json!({"message": id, "answers": id});
    post.post("/send", answer);
    post.deliver_all();
    post.arrive("c@example.net", "Discount cheap watches", "Buy");
    post.learn();
    assert_eq!(post.subjects("/"), ["Cheap watches discount"]);
}
