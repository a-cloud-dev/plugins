use crate::kit::Post;
use crate::programs::Program;

const WORDS: &str = "From: <1@example.org>\r\nTo: <2@example.org>\r\nSubject: Boat\r\n\
    Message-ID: <boat@example.org>\r\n\r\nHi\r\n";

fn hand_in(post: &mut Post) {
    post.app.app_password("1", "ada", "word");
    let mut client = post.app.connect(465).unwrap();
    let mut say = |text: &str| {
        client.send(format!("{text}\r\n")).unwrap();
        String::from_utf8(client.received().unwrap()).unwrap()
    };
    say("EHLO phone");
    assert!(say("AUTH PLAIN AGFkYQB3b3Jk").starts_with("235 "));
    say("MAIL FROM:<1@example.org>");
    say("RCPT TO:<2@example.org>");
    say("DATA");
    let sent = WORDS.replace("\r\n\r\nHi", "\r\nBcc: <lena@example.com>\r\n\r\nHi");
    assert!(say(&format!("{sent}.")).starts_with("250 "));
}

#[test]
fn what_a_program_hands_in_lies_under_sent_once() {
    let mut post = Post::start();
    hand_in(&mut post);
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
    let mut program = Program::connect(&mut post);
    assert!(
        program
            .done("STATUS Sent (MESSAGES)")
            .contains("MESSAGES 1")
    );

    let whole = WORDS.replace("Subject", "Bcc: <lena@example.com>\r\nSubject");
    program.append("Sent", "(\\Seen)", &whole);
    assert!(
        program
            .done("STATUS Sent (MESSAGES)")
            .contains("MESSAGES 1")
    );
    program.done("SELECT Sent");
    assert!(program.done("FETCH 1 BODY.PEEK[]").contains("Bcc: <lena@"));
    program.append("Sent", "(\\Seen)", &whole);
    assert!(
        program
            .done("STATUS Sent (MESSAGES)")
            .contains("MESSAGES 2")
    );
    assert_eq!(post.ben().subjects("/"), ["Boat"]);
}

#[test]
fn a_program_that_keeps_its_copy_first_gets_no_second() {
    let mut post = Post::start();
    let mut program = Program::connect(&mut post);
    program.append("Sent", "(\\Seen)", WORDS);
    hand_in(&mut post);
    assert!(
        program
            .done("STATUS Sent (MESSAGES)")
            .contains("MESSAGES 1")
    );
}

#[test]
fn a_copy_moved_from_the_queue_of_a_program_takes_the_place() {
    let mut post = Post::start();
    let mut program = Program::connect(&mut post);
    program.done("CREATE Queue");
    program.append("Queue", "(\\Seen)", WORDS);
    hand_in(&mut post);
    program.done("SELECT Queue");
    program.done("UID MOVE 1 Sent");
    assert!(
        program
            .done("STATUS Sent (MESSAGES)")
            .contains("MESSAGES 1")
    );
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
}

#[test]
fn what_a_program_puts_among_drafts_is_one() {
    let mut post = Post::start();
    let mut program = Program::connect(&mut post);
    program.append("Drafts", "(\\Seen NonJunk)", WORDS);
    program.done("SELECT Drafts");
    assert!(program.done("FETCH 1 FLAGS").contains("\\Draft"));
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
}
