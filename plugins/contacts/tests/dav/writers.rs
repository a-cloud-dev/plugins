use std::thread;
use std::time::Duration;

use acloud::db::statement;

use super::{BOOK, Reply, ask};
use crate::kit::{Kit, card};

/// Sends both writes of one card while a third holds its book, so that each is
/// on its way before either is made.
fn at_once(kit: &mut Kit, etag: &str, method: &'static str) -> Vec<u16> {
    let writers = ["Ida Lund", "Ida Berg"].map(|name| {
        let (session, etag) = (kit.app.session(), etag.to_owned());
        move || {
            let mut other = session.open().expect("a second session");
            let path = format!("{BOOK}a.vcf");
            let data = card("a", name, "");
            let headers = [("if-match", etag.as_str())];
            ask(&mut other, (method, &path), &headers, data.as_bytes()).status
        }
    });
    let started = kit.app.run(|| {
        statement("UPDATE address_book SET turn = turn").execute()?;
        let started = writers.map(thread::spawn);
        thread::sleep(Duration::from_millis(1500));
        Ok(started)
    });
    let started = started.expect("held").into_iter();
    let mut statuses: Vec<u16> = started
        .map(|writer| writer.join().expect("a writer"))
        .collect();
    statuses.sort_unstable();
    statuses
}

fn stored(kit: &mut Kit) -> String {
    kit.put_card("a.vcf", &card("a", "Ida", "")).header("etag")
}

#[test]
fn of_two_programs_writing_one_contact_exactly_one_is_told_it_changed() {
    for method in ["PUT", "DELETE"] {
        let mut kit = Kit::start();
        let etag = stored(&mut kit);

        assert_eq!(at_once(&mut kit, &etag, method), [204, 412], "{method}");
    }
}

#[test]
fn a_list_of_etags_matches_one_of_them_or_changes_nothing() {
    let mut kit = Kit::start();
    let etag = stored(&mut kit);
    let path = format!("{BOOK}a.vcf");
    let data = card("a", "Ida Berg", "");
    for method in ["PUT", "DELETE"] {
        for header in [r#""wrong", "other""#, "", r#""open"#] {
            let answer = kit.dav(method, &path, &[("if-match", header)], &data);
            assert_eq!(answer.status, 412, "{method} {header:?}");
        }
    }
    let listed = format!(r#""wrong", {etag}"#);
    let kept = kit.dav("PUT", &path, &[("if-match", &listed)], &data);
    assert_eq!(kept.status, 204);
}
