use acloud::db::statement;
use acloud::serde_json::json;
use acloud::testing::Client;
use mail::connected::{self, Outcome};

use super::connecting::{add, enter};
use super::kit::Post;
use super::provider::{Provider, mail};
use super::slow::many_mailboxes;

fn runs(post: &mut Post) -> bool {
    post.app.run(connected::claim).unwrap().is_some()
}

fn in_a_round() -> (Post, Provider, (Client, Client)) {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", &mail("Boat"));
    });
    let mut both = provider.meet(&mut post);
    while !provider.said.contains("LIST") {
        provider.carry(&mut both, 1);
    }
    (post, provider, both)
}

#[test]
fn a_round_counts_until_its_end_and_not_only_until_it_signed_in() {
    let mut post = many_mailboxes(&["1"], 10);
    let first = post.app.run(connected::claim).unwrap().unwrap();
    post.app
        .run(|| connected::settle(first.id, first.round, &Outcome::SignedIn))
        .unwrap();
    assert!(runs(&mut post));
    assert!(!runs(&mut post));
}

#[test]
fn a_new_password_stops_the_round_that_runs_and_starts_its_own_after_it() {
    let (mut post, mut provider, mut both) = in_a_round();
    enter(&mut post, provider.id, json!({"password": "other"}));
    assert!(!provider.visited(), "the old round still runs");
    provider.said.clear();
    provider.carry(&mut both, 100);
    assert!(both.0.is_closed());
    assert!(provider.said.is_empty(), "{}", provider.said);
    assert!(provider.visited(), "the new one starts at once");
}

#[test]
fn a_mailbox_connected_anew_adds_no_third_round() {
    let (mut post, mut provider, mut both) = in_a_round();
    post.whose = None;
    let mut id = provider.id;
    for _ in 0..3 {
        post.delete(&format!("/mailboxes/{id}"));
        id = add(&mut post, "ben@web.de");
        enter(&mut post, id, json!({"password": "word"}));
    }
    let mut more = 0;
    while provider.visited() {
        more += 1;
    }
    assert_eq!(more, 1, "two rounds of one person at most");
    provider.said.clear();
    provider.carry(&mut both, 100);
    assert!(both.0.is_closed());
    assert!(provider.said.is_empty(), "{}", provider.said);
    assert!(provider.visited());
}

#[test]
fn each_piece_of_a_large_mail_keeps_the_others_away_anew() {
    let mut post = many_mailboxes(&["1"], 1);
    let one = post.app.run(connected::claim).unwrap().unwrap();
    let nearly = "UPDATE visit SET until = now() + interval '1 second'";
    post.app.run(|| statement(nearly).execute()).unwrap();
    post.app.run(|| connected::hold(one.id, one.round)).unwrap();
    let left = "SELECT count(*) FROM visit WHERE until > now() + interval '9 minutes'";
    let left = post.app.run(|| statement(left).one::<(i64,)>()).unwrap();
    assert_eq!(left, Some((1,)));
    post.app
        .run(|| statement("UPDATE connected SET due_at = now()").execute())
        .unwrap();
    assert!(!runs(&mut post));
}
