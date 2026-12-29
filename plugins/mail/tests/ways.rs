use acloud::serde_json::json;
use acloud::testing::{Certificate, Client, Server};

use super::connecting::{add, enter, greeted, heard, is, start, state};
use super::kit::Post;

fn offering(ways: &str) -> (Post, Server, Client) {
    let mut post = start();
    let mut server = post.app.server("posteo.de", 993, Certificate::Valid);
    let id = add(&mut post, "ada@posteo.de");
    enter(&mut post, id, json!({"password": "sea-word"}));
    let mut client = server.visitor().unwrap();
    client.send("* OK ready\r\n").unwrap();
    assert_eq!(heard(&mut client), "a0 CAPABILITY\r\n");
    let said = format!("* CAPABILITY IMAP4rev1 {ways}\r\na0 OK done\r\n");
    client.send(&said).unwrap();
    (post, server, client)
}

fn asked_apart() -> (Post, Server, Client) {
    let (post, server, mut client) = offering("AUTH=LOGIN");
    assert_eq!(heard(&mut client), "a1 AUTHENTICATE LOGIN\r\n");
    client.send("+ VXNlcm5hbWU6\r\n").unwrap();
    assert_eq!(heard(&mut client), "YWRhQHBvc3Rlby5kZQ==\r\n");
    client.send("+ UGFzc3dvcmQ6\r\n").unwrap();
    assert_eq!(heard(&mut client), "c2VhLXdvcmQ=\r\n");
    (post, server, client)
}

#[test]
fn a_server_that_asks_for_name_and_password_apart_is_entered() {
    let (mut post, _server, mut client) = asked_apart();
    client.send("a1 OK in\r\n").unwrap();
    assert_eq!(state(&mut post), is("on", ""));
}

#[test]
fn a_wrong_password_is_told_on_this_way_too() {
    let (mut post, _server, mut client) = asked_apart();
    client.send("a1 NO [AUTHENTICATIONFAILED] no\r\n").unwrap();
    assert_eq!(state(&mut post), is("asking", "refused"));
}

#[test]
fn the_shorter_way_is_taken_where_both_are_offered() {
    let (_post, _server, mut client) = offering("AUTH=LOGIN AUTH=PLAIN");
    assert_eq!(heard(&mut client), "a1 AUTHENTICATE PLAIN\r\n");
}

#[test]
fn a_server_with_no_way_we_know_is_not_called_silent() {
    let (mut post, _server, mut client) = offering("AUTH=GSSAPI");
    assert_eq!(heard(&mut client), "a1 AUTHENTICATE PLAIN\r\n");
    client.send("a1 NO not this way\r\n").unwrap();
    assert_eq!(heard(&mut client), "");
    assert_eq!(state(&mut post), is("asking", "unsuited"));
}

#[test]
fn a_server_that_is_busy_is_asked_later() {
    let mut post = start();
    let mut server = post.app.server("posteo.de", 993, Certificate::Valid);
    let id = add(&mut post, "ada@posteo.de");
    enter(&mut post, id, json!({"password": "sea-word"}));
    let mut client = greeted(&mut server);
    heard(&mut client);
    client.send("a1 NO [UNAVAILABLE] later\r\n").unwrap();
    assert_eq!(heard(&mut client), "");
    assert_eq!(state(&mut post), is("asking", "unreachable"));
}
