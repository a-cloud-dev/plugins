use std::collections::BTreeSet;
use std::thread;

use super::{BENS, BOOK, Reply, ask, between, count, sync, token};
use acloud::db::statement;

use crate::kit::{Kit, card};

fn query(filter: &str, limit: &str) -> String {
    format!(
        r#"<c:addressbook-query xmlns:c="urn:ietf:params:xml:ns:carddav" xmlns:d="DAV:"><d:prop><d:getetag/><c:address-data/></d:prop><c:filter>{filter}</c:filter>{limit}</c:addressbook-query>"#
    )
}

fn named(text: &str) -> String {
    format!(r#"<c:prop-filter name="FN"><c:text-match>{text}</c:text-match></c:prop-filter>"#)
}

#[test]
fn a_query_finds_cards_by_what_they_hold() {
    let mut kit = Kit::start();
    for (uid, name) in [("a", "Ida Lund"), ("b", "Bo Lund"), ("c", "Jörg Lunde")] {
        kit.put_card(&format!("{uid}.vcf"), &card(uid, name, ""));
    }
    let found = kit.report(BOOK, &query(&named("LUND"), ""));
    assert_eq!(
        count(&found, "<card:address-data>BEGIN:VCARD&#13;"),
        3,
        "{found}"
    );
    let found = kit.report(BOOK, &query(&named("jörg"), ""));
    assert!(count(&found, "<d:response>") == 1 && found.contains("c.vcf"));
    assert_eq!(count(&kit.report(BOOK, &query("", "")), "<d:response>"), 3);
    assert_eq!(
        count(
            &kit.report(BOOK, &query(&named("nobody"), "")),
            "<d:response>"
        ),
        0
    );
    let few = "<c:limit><c:nresults>2</c:nresults></c:limit>";
    let cut = kit.report(BOOK, &query(&named("lund"), few));
    assert_eq!(count(&cut, "BEGIN:VCARD"), 2);
    assert!(
        cut.contains(&format!("<d:href>{BOOK}</d:href><d:status>HTTP/1.1 507")),
        "{cut}"
    );
}

#[test]
fn multiget_returns_what_exists_and_404_for_the_rest() {
    let mut kit = Kit::start();
    kit.put_card("a b.vcf", &card("a", "Ida Lund", ""));
    let body = format!(
        r#"<c:addressbook-multiget xmlns:c="urn:ietf:params:xml:ns:carddav" xmlns:d="DAV:"><d:prop><d:getetag/><c:address-data content-type="text/vcard" version="3.0"/></d:prop><d:href>https://cloud.example.org{BOOK}a%20b.vcf</d:href><d:href>{BOOK}missing.vcf</d:href><d:href>{BENS}contacts/a.vcf</d:href></c:addressbook-multiget>"#
    );
    let found = kit.report(BOOK, &body);
    assert_eq!(count(&found, "<d:response>"), 3);
    assert!(found.contains("a%20b.vcf") && found.contains("UID:a"));
    assert_eq!(count(&found, "404 Not Found"), 2);
}

#[test]
fn a_sync_tells_changes_and_what_is_gone_since_a_token() {
    let mut kit = Kit::start();
    kit.put_card("a.vcf", &card("a", "Ida Lund", ""));
    kit.put_card("b.vcf", &card("b", "Bo Lund", ""));
    let first = kit.report(BOOK, &sync(""));
    assert_eq!(count(&first, "<d:response>"), 2);
    assert_eq!(token(&first), "http://sabre.io/ns/sync/2");
    kit.dav("DELETE", &format!("{BOOK}a.vcf"), &[], "");
    kit.put_card("b.vcf", &card("b", "Bo Holm", ""));
    kit.put_card("c.vcf", &card("c", "Cy Lund", ""));
    let delta = kit.report(BOOK, &sync(&token(&first)));
    assert_eq!(count(&delta, "<d:response>"), 3, "{delta}");
    assert!(delta.contains("a.vcf</d:href><d:status>HTTP/1.1 404 Not Found"));
    assert_eq!(token(&delta), "http://sabre.io/ns/sync/5");
    for bad in [
        "http://other/9",
        "http://sabre.io/ns/sync/99",
        "http://sabre.io/ns/sync/x",
    ] {
        let refused = kit.dav("REPORT", BOOK, &[], &sync(bad));
        assert_eq!(refused.status, 403);
        assert!(refused.text().contains("<d:valid-sync-token/>"));
    }
}

#[test]
fn a_name_written_again_for_someone_else_is_told_once_as_changed() {
    let mut kit = Kit::start();
    kit.put_card("a.vcf", &card("a", "Ida Lund", ""));
    kit.put_card("b.vcf", &card("b", "Bo Lund", ""));
    assert_eq!(kit.names("/"), ["Bo Lund", "Ida Lund"]);
    let before = token(&kit.report(BOOK, &sync("")));
    kit.dav("DELETE", &format!("{BOOK}a.vcf"), &[], "");
    let written = kit.put_card("a.vcf", &card("other", "Cy Berg", ""));
    assert_eq!(written.status, 201);
    let replaced = kit.put_card("b.vcf", &card("another", "Di Berg", ""));
    assert_eq!(replaced.status, 204, "{}", replaced.text());
    let delta = kit.report(BOOK, &sync(&before));
    assert_eq!(count(&delta, "<d:response>"), 2, "{delta}");
    assert!(delta.contains(&written.header("etag")) && !delta.contains("404 Not Found"));
    assert_eq!(kit.names("/"), ["Cy Berg", "Di Berg"]);
}

#[test]
fn a_long_first_round_in_parts_misses_nothing() {
    let mut kit = Kit::start();
    for uid in ["a", "b", "c", "d", "e"] {
        kit.put_card(&format!("{uid}.vcf"), &card(uid, "Ida Lund", ""));
    }
    let part = |token: &str| {
        sync(token).replace(
            "<d:prop>",
            "<d:limit><d:nresults>2</d:nresults></d:limit><d:prop>",
        )
    };
    let first = kit.report(BOOK, &part(""));
    assert_eq!(count(&first, "<d:getetag>"), 2);
    assert!(first.contains("507 Insufficient Storage"));
    kit.dav("DELETE", &format!("{BOOK}a.vcf"), &[], "");
    kit.dav("DELETE", &format!("{BOOK}d.vcf"), &[], "");
    let second = kit.report(BOOK, &part(&token(&first)));
    assert!(second.contains("c.vcf") && second.contains("e.vcf") && second.contains("507"));
    let last = kit.report(BOOK, &part(&token(&second)));
    assert!(
        last.contains("a.vcf") && last.contains("d.vcf") && !last.contains("507 Insufficient"),
        "{last}"
    );
    assert_eq!(token(&last), "http://sabre.io/ns/sync/7");
}

#[test]
fn two_phones_write_while_a_third_syncs_and_loses_nothing() {
    const EACH: usize = 40;
    let mut kit = Kit::start();
    kit.propfind(BOOK, "0", "");
    let writers = ["x", "y"].map(|who| {
        let session = kit.app.session();
        thread::spawn(move || {
            let mut app = session.open().expect("a second session");
            for at in 0..EACH {
                let path = format!("{BOOK}{who}{at}.vcf");
                let data = card(&format!("{who}{at}"), "Ida Lund", "");
                let made = ask(&mut app, "ada", ("PUT", &path), &[], data.as_bytes());
                assert_eq!(made.status, 201, "{}", made.text());
            }
        })
    });
    let mut seen = BTreeSet::new();
    let mut since = String::new();
    let mut rounds = 0;
    loop {
        let is_last = writers.iter().all(thread::JoinHandle::is_finished);
        let delta = kit.report(BOOK, &sync(&since));
        since = token(&delta);
        let names = delta.split("contacts/").skip(1);
        seen.extend(names.filter_map(|rest| Some(rest.split_once(".vcf")?.0.to_owned())));
        rounds += 1;
        if is_last {
            break;
        }
    }
    for writer in writers {
        writer.join().expect("the writer ends");
    }
    assert_eq!(seen.len(), 2 * EACH, "after {rounds} rounds");
    assert!(since.ends_with("/80"), "{since}");
}

#[test]
fn hostile_questions_are_refused() {
    let mut kit = Kit::start();
    let bomb = r#"<!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><d:propfind xmlns:d="DAV:"><d:prop>&b;</d:prop></d:propfind>"#;
    let deep = format!("{}{}", "<a>".repeat(200), "</a>".repeat(200));
    let unknown = r#"<d:propfind xmlns:d="DAV:">&b;</d:propfind>"#;
    for body in [bomb, &deep, unknown, "<open"] {
        let refused = kit.dav("PROPFIND", BOOK, &[("Depth", "0")], body);
        assert_eq!(refused.status, 400, "{body}");
    }
    let broken = ask(&mut kit.app, "ada", ("REPORT", BOOK), &[], &[0xff, 0xfe]);
    assert_eq!(broken.status, 400);
    for headers in [&[][..], &[("Depth", "infinity")]] {
        let endless = kit.dav("PROPFIND", BOOK, headers, "");
        assert_eq!(endless.status, 403);
        assert!(endless.text().contains("propfind-finite-depth"));
    }
    assert_eq!(kit.dav("REPORT", BOOK, &[], "").status, 400);
    assert_eq!(kit.dav("REPORT", BOOK, &[], "<x/>").status, 501);
    assert_eq!(kit.dav("LOCK", BOOK, &[], "").status, 405);
    let odd = kit.propfind(
        BOOK,
        "0",
        r#"<d:propfind xmlns:d="DAV:"><d:prop><x xmlns="a&quot;&gt;&lt;b"/></d:prop></d:propfind>"#,
    );
    assert_eq!(between(&odd, "<x xmlns=\"", "\"/>"), "a&quot;&gt;&lt;b");
}

#[test]
fn a_large_answer_is_kept_for_the_phone_and_given_back_after_an_hour() {
    let mut kit = Kit::start();
    let note = format!("NOTE:{}<&>", "a".repeat(600_000));
    for name in ["a", "b", "c"] {
        kit.put_card(&format!("{name}.vcf"), &card(name, "Ida Lund", &note));
    }
    let all = r#"<c:addressbook-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:carddav"><d:prop><c:address-data/></d:prop></c:addressbook-query>"#;
    let answer = kit.dav("REPORT", BOOK, &[("Depth", "1")], all);
    assert_eq!(answer.status, 207);
    let blob = answer.blob.expect("too large for one piece");
    let read = |id: &str| acloud::blobs::get(id)?.bytes();
    let text = kit.app.run(|| read(&blob)).expect("the answer");
    let text = String::from_utf8(text).expect("text");
    assert_eq!(count(&text, "&lt;&amp;&gt;&#13;"), 3);
    assert!(text.ends_with("</d:multistatus>"));
    let held = |kit: &mut Kit, age: &str| {
        let text = "UPDATE reply SET at = at - cast($1 AS interval)";
        kit.app.run(|| {
            statement(text).bind(age.to_owned()).execute()?;
            contacts::dav::forget_replies()?;
            statement("SELECT blob FROM reply").rows::<(String,)>()
        })
    };
    assert_eq!(held(&mut kit, "50 minutes").expect("held").len(), 1);
    assert!(held(&mut kit, "11 minutes").expect("held").is_empty());
    assert!(kit.app.run(|| read(&blob)).is_err());
}
