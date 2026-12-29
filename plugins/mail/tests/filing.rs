use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::serde_json::Value;
use acloud::testing::Certificate;

use super::kit::Post;
use super::outlet::{HOST, Outlet, count, letter, send, time_passes, troubles};
use super::provider::Provider;

const LENA: &str = "lena@example.com";

fn there(provider: &mut Provider, subject: &str) -> usize {
    provider.program.done("SELECT Sent");
    let said = provider.program.done(&format!("SEARCH SUBJECT {subject}"));
    let line = said.lines().find(|line| line.starts_with("* SEARCH"));
    line.map_or(0, |line| {
        line.split(' ')
            .skip(2)
            .filter(|one| !one.is_empty())
            .count()
    })
}

fn rounds(post: &mut Post, provider: &mut Provider, count: usize) {
    for _ in 0..count {
        time_passes(post);
        provider.again(post);
    }
}

fn sent(post: &mut Post, outlet: &mut Outlet) {
    send(post, letter("k1", &[LENA], "Boat"));
    outlet.take();
}

#[test]
fn a_provider_that_keeps_no_copy_gets_exactly_one() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    sent(&mut post, &mut outlet);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Boat"), 0, "it is first given time");
    rounds(&mut post, &mut provider, 1);
    assert_eq!(there(&mut provider, "Boat"), 1);
    assert!(provider.program.done("FETCH 1 FLAGS").contains("\\Seen"));
    assert_eq!(count(&mut post, "posting"), 0);
    rounds(&mut post, &mut provider, 2);
    assert_eq!(there(&mut provider, "Boat"), 1);
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
    let page = post.page("/?in=sent");
    assert_eq!(page["list"]["rows"][0]["count"], 1);
}

#[test]
fn a_provider_that_keeps_a_copy_itself_gets_no_second_one() {
    let (mut post, mut provider, outlet) = Outlet::start();
    outlet.shut();
    let address = "INSERT INTO address (tenant, domain, local, person, main)
        SELECT tenant, 'web.de', 'ben', '2', false FROM address LIMIT 1";
    post.app.run(|| statement(address).execute()).unwrap();
    let domains = SettingValue::Text("example.org, web.de".to_owned());
    post.app.set_setting("domains", domains);
    let mut server = post.app.server(HOST, 465, Certificate::Valid);
    send(&mut post, letter("k1", &["1@example.org"], "Boat"));
    let mut both = (server.visitor().unwrap(), post.app.connect(465).unwrap());
    provider.carry(&mut both, 1000);
    assert_eq!(
        troubles(&mut post),
        Vec::<Value>::new(),
        "{}",
        provider.said
    );
    assert_eq!(there(&mut provider, "Boat"), 1);
    rounds(&mut post, &mut provider, 3);
    assert_eq!(there(&mut provider, "Boat"), 1);
    assert!(!provider.said.contains("APPEND"));
    assert_eq!(count(&mut post, "posting"), 0);
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
    assert_eq!(post.page("/?in=sent")["list"]["rows"][0]["count"], 1);
}

#[test]
fn a_copy_whose_end_is_unknown_is_looked_for_before_a_second_one() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    sent(&mut post, &mut outlet);
    time_passes(&mut post);
    let now = "UPDATE connected SET due_at = now() - interval '1 second'";
    post.app.run(|| statement(now).execute()).unwrap();
    post.app.news_were_missed().unwrap();
    let mut both = provider.meet(&mut post);
    let mut steps = 0;
    while there(&mut provider, "Boat") == 0 {
        provider.carry(&mut both, 1);
        steps += 1;
        assert!(steps < 200, "no copy came");
    }
    both.0.leave().unwrap();
    rounds(&mut post, &mut provider, 3);
    assert_eq!(there(&mut provider, "Boat"), 1);
    assert_eq!(count(&mut post, "posting"), 0);
}

#[test]
fn a_mail_of_unknown_end_that_lies_there_did_go_out() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let (client, _, mail) = outlet.given();
    client.leave().unwrap();
    assert_eq!(troubles(&mut post).len(), 1);
    rounds(&mut post, &mut provider, 1);
    assert_eq!(troubles(&mut post).len(), 1);
    assert_eq!(
        there(&mut provider, "Boat"),
        0,
        "nobody knows that it was sent"
    );
    let mail = mail.trim_end_matches(".\r\n").to_owned();
    provider.program.append("Sent", "(\\Seen)", &mail);
    rounds(&mut post, &mut provider, 1);
    assert!(troubles(&mut post).is_empty());
    assert_eq!(there(&mut provider, "Boat"), 1);
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
}

#[test]
fn a_mail_that_was_thrown_away_meanwhile_is_not_put_there() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    sent(&mut post, &mut outlet);
    let talk = post.row("/?in=sent", "Boat")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    post.deed("trash", &[&talk], "sent", "");
    post.deed("delete", &[&talk], "trash", "");
    rounds(&mut post, &mut provider, 2);
    assert_eq!(there(&mut provider, "Boat"), 0);
    assert_eq!(count(&mut post, "posting"), 0);
}

#[test]
fn a_copy_that_lies_there_too_early_does_not_stop_the_mail() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let (mut client, _, mail) = outlet.given();
    let mail = mail.trim_end_matches(".\r\n").to_owned();
    provider.program.append("Sent", "(\\Seen)", &mail);
    client.send("451 not now\r\n").unwrap();
    provider.again(&mut post);
    assert_eq!(count(&mut post, "posting"), 1);
    time_passes(&mut post);
    outlet.take();
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
    rounds(&mut post, &mut provider, 3);
    assert_eq!(there(&mut provider, "Boat"), 1);
    assert_eq!(count(&mut post, "posting"), 0);
}
