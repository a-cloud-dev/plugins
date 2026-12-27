use acloud::serde_json::Value;

use crate::kit::Post;
use crate::programs::Program;

fn stored(post: &mut Post, words: &str) -> Value {
    post.app.app_password("1", "ada", "word");
    let mut program = Program::connect(post);
    program.append("INBOX", "(NonJunk $Forwarded boats)", words);
    let row = post.page("/")["list"]["rows"][0].clone();
    let id = row["id"].as_str().unwrap();
    post.page(&format!("/?open={id}"))
}

#[test]
fn everyone_a_letter_went_to_is_there_to_be_answered() {
    let mut post = Post::start();
    let people: Vec<String> = (0..95)
        .map(|n| format!("\"Berg, Person {n}\" <person-{n}@example.com>"))
        .collect();
    let words = format!(
        "From: \"Lind, Lena\" <lena@example.com>\r\nTo: {}\r\nSubject: Boat\r\n\r\nHi\r\n",
        people.join(",\r\n ")
    );
    let page = stored(&mut post, &words);
    let message = &page["open"]["messages"][0];
    assert_eq!(message["to"].as_array().unwrap().len(), 95);
    assert_eq!(message["to"][94]["name"], "Berg, Person 94");
    assert_eq!(message["to"][94]["address"], "person-94@example.com");
    assert_eq!(message["from"]["name"], "Lind, Lena");
}

#[test]
fn a_letter_from_nobody_says_so_and_marks_of_programs_are_no_labels() {
    let mut post = Post::start();
    let page = stored(&mut post, "Subject: Boat\r\n\r\nHi\r\n");
    let row = &page["list"]["rows"][0];
    assert_eq!(row["people"][0], "Unknown sender");
    assert_eq!(row["labels"], acloud::serde_json::json!(["boats"]));
    let labels = page["frame"]["labels"].as_array().unwrap();
    assert!(labels.iter().all(|one| one["keyword"] != "nonjunk"));
    assert!(labels.iter().any(|one| one["keyword"] == "boats"));
}
