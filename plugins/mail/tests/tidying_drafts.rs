use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::kit::Post;
use super::outlet::{Outlet, letter, send};
use super::provider::{Provider, mail};
use super::tidying::{nothing_written, there, wishes};

pub fn theirs(post: &mut Post, provider: &mut Provider) -> String {
    let draft = mail("Boat").replace("lena@", "ben@");
    provider.program.append("Drafts", "(\\Draft)", &draft);
    provider.whole(post);
    let page = post.page("/?in=drafts");
    let talk = page["list"]["rows"][0]["id"].as_str().unwrap().to_owned();
    let page = post.page(&format!("/?in=drafts&open={talk}"));
    let draft = &page["open"]["messages"][0]["id"];
    draft.as_str().unwrap().to_owned()
}

pub fn written(key: &str, draft: &str) -> Value {
    let mut written = letter(key, &["lena@example.com"], "Boat");
    written["draft"] = json!(draft);
    written
}

#[test]
fn a_draft_from_there_that_is_sent_here_disappears_there() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    let saved = post.ask("/drafts", written("s1", &draft));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    let saved = post.ask("/drafts", written("s2", &saved));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    provider.said.clear();
    provider.whole(&mut post);
    nothing_written(&provider);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"], "only once");
    send(&mut post, written("k1", &saved));
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 1, "not sent yet");
    outlet.take();
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    provider.whole(&mut post);
    assert!(post.subjects("/?in=drafts").is_empty());
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_draft_whose_mail_is_refused_stays_there() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    send(&mut post, written("k1", &draft));
    let mut client = outlet.entered();
    client.received().unwrap();
    client.send("553 5.7.1 not owned by you\r\n").unwrap();
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 1);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
}

#[test]
fn a_draft_from_there_that_is_discarded_here_goes_to_the_trash_there() {
    let (mut post, mut provider, _outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    let saved = post.ask("/drafts", written("s1", &draft));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    assert_eq!(post.delete(&format!("/drafts/{saved}")), Answer::Done);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"], "only once");
}
