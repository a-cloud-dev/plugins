use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::dav::{BOOK, count as count_in, sync, token};
use crate::kit::{Kit, card, write};
use contacts::shelf::Changes;

const PEOPLE: usize = 1_250;
const MOST_A_RUN: i64 = 500;

fn count(kit: &mut Kit, sql: &'static str) -> i64 {
    let one = || statement(sql).one::<(i64,)>();
    kit.app.run(one).expect("an answer").map_or(0, |(n,)| n)
}

fn run(kit: &mut Kit, sql: &'static str) {
    kit.app.run(|| statement(sql).execute()).expect("a change");
}

fn crowd() -> Kit {
    let mut kit = Kit::start();
    let book = kit.book();
    let mut changes = Changes::default();
    for n in 0..PEOPLE {
        let number = format!("TEL:+49 1555 {n:07}\n");
        let text = card(&format!("p{n}"), &format!("Pia{n:04} Berg"), &number);
        changes.add(&book, &format!("p{n}"), text);
    }
    kit.app.run(|| write(changes)).expect("all are taken");
    kit
}

#[test]
fn a_large_book_is_noted_again_in_small_runs_until_the_last() {
    let mut kit = crowd();
    run(&mut kit, "UPDATE card SET haystack = 'old'");
    run(&mut kit, "UPDATE address_book SET noted = 0");
    let mut runs = 0;
    let mut left = i64::try_from(PEOPLE).unwrap();
    while left > 0 {
        kit.app.stand_ins().jobs.clear();
        kit.app.run_job("renew", "null").expect("the job runs");
        let now = count(&mut kit, "SELECT count(*) FROM card WHERE haystack = 'old'");
        assert!(left - now <= MOST_A_RUN && now < left, "{left} {now}");
        left = now;
        runs += 1;
    }
    assert!(runs >= 3, "{runs}");
}

#[test]
fn a_large_book_is_found_again_as_a_whole() {
    let mut kit = crowd();
    kit.app.run_jobs().expect("the jobs run");
    kit.app.stand_ins().search.clear();
    let book: i64 = kit.book().parse().unwrap();
    let from = json!({"book": book, "after": 0}).to_string();
    kit.app.run_job("index_book", &from).expect("the job runs");
    assert!(kit.app.run_jobs().expect("the jobs run") >= 2);
    assert_eq!(kit.app.stand_ins().search.len(), PEOPLE);
}

#[test]
fn a_large_bin_and_its_photos_go_in_the_night() {
    let mut kit = crowd();
    let ids = "SELECT id FROM card ORDER BY id LIMIT 1100";
    let ids: Vec<(i64,)> = kit.app.run(|| statement(ids).rows()).expect("numbers");
    for some in ids.chunks(200) {
        let some: Vec<i64> = some.iter().map(|(id,)| *id).collect();
        kit.post("/delete", json!({"ids": some}));
    }
    assert_eq!(count(&mut kit, "SELECT count(*) FROM card"), 150);
    for n in 0..450_u32 {
        let blob = kit
            .app
            .stand_ins()
            .attach("p.png", "image/png", &n.to_be_bytes());
        let id = blob.id.clone();
        let sql = "INSERT INTO photo (hash, blob, media_type, made_at)
            VALUES ($1, $1, 'image/png', now() - interval '2 days')";
        let made = kit.app.run(|| statement(sql).bind(id).execute());
        made.expect("a photo");
    }
    run(&mut kit, "UPDATE change SET at = at - interval '31 days'");
    kit.app.run_job("tidy", "null").expect("the job runs");
    assert!(kit.app.run_jobs().expect("the jobs run") >= 3);
    assert_eq!(count(&mut kit, "SELECT count(*) FROM change"), 0);
    assert_eq!(count(&mut kit, "SELECT count(*) FROM photo"), 0);
}

#[test]
fn a_large_step_is_undone_to_its_last_contact() {
    let mut kit = crowd();
    let ids = kit.data("/ids");
    kit.whole(Method::Put, "/star", json!({"ids": ids, "on": true}));
    let starred = "SELECT count(*) FROM card WHERE starred";
    assert_eq!(count(&mut kit, starred), 1_250);
    let deed = kit.props("/history")["deeds"]["rows"][0].clone();
    kit.whole(Method::Post, "/undo", json!({"step": deed["step"]}));
    assert_eq!(count(&mut kit, starred), 0);
    let again = kit.post("/undo", json!({"step": deed["step"]}));
    assert!(!matches!(again, Answer::Data(_)), "{again:?}");
}

#[test]
fn a_large_book_goes_back_in_time_to_its_last_contact() {
    let mut kit = crowd();
    let ids = kit.data("/ids");
    run(&mut kit, "UPDATE change SET at = at - interval '1 hour'");
    kit.whole(Method::Put, "/star", json!({"ids": ids, "on": true}));
    let at = acloud::Timestamp::now().minus(std::time::Duration::from_secs(600));
    kit.whole(Method::Post, "/restore/time", json!({"at": at}));
    assert_eq!(
        count(&mut kit, "SELECT count(*) FROM card WHERE starred"),
        0
    );
    assert_eq!(count(&mut kit, "SELECT count(*) FROM card"), 1_250);
}

#[test]
fn a_whole_large_book_is_chosen_and_deleted() {
    let mut kit = crowd();
    let ids = kit.data("/ids");
    assert_eq!(ids.as_array().map(Vec::len), Some(PEOPLE));
    let first = kit.props("/")["found"]["rows"][0]["id"].clone();
    assert_eq!(ids[0], first);
    kit.whole(Method::Post, "/delete", json!({"ids": ids}));
    assert_eq!(count(&mut kit, "SELECT count(*) FROM card"), 0);
}

#[test]
fn a_program_that_names_no_limit_reads_a_large_book_in_parts() {
    let mut kit = crowd();
    let whole = |since: &str| {
        sync(since)
            .replace("<d:getetag/>", "<d:getetag/><c:address-data/>")
            .replace(
                "xmlns:d=\"DAV:\"",
                "xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\"",
            )
    };
    let (mut since, mut read) = (String::new(), Vec::new());
    loop {
        let part = kit.report(BOOK, &whole(&since));
        since = token(&part);
        read.push(count_in(&part, "BEGIN:VCARD"));
        if !part.contains("507 Insufficient Storage") {
            break;
        }
    }
    assert_eq!(read, [500, 500, 250]);
}

#[test]
fn a_book_that_failed_before_lets_the_others_go_first() {
    let mut kit = crowd();
    kit.app.run_jobs().expect("the jobs run");
    run(&mut kit, "UPDATE card SET haystack = 'old'");
    run(&mut kit, "UPDATE address_book SET noted = 0, stalled = 1");
    kit.ben().create(json!({"name": "Ida Lund"}));
    run(&mut kit, "UPDATE card SET haystack = 'old'");
    run(
        &mut kit,
        "UPDATE address_book SET noted = 0 WHERE owner = '2'",
    );
    kit.app.stand_ins().jobs.clear();
    kit.app.run_job("renew", "null").expect("the job runs");
    let bens = "SELECT count(*) FROM card c JOIN address_book b ON b.id = c.book
        WHERE b.owner = '2' AND c.haystack = 'old'";
    assert_eq!(count(&mut kit, bens), 0);
    let waiting = "SELECT count(*) FROM address_book WHERE stalled > 0 AND noted > 0";
    assert_eq!(count(&mut kit, waiting), 0);
}

#[test]
fn every_birthday_of_a_large_book_is_told_in_order() {
    let mut kit = crowd();
    run(
        &mut kit,
        "UPDATE card SET birthday = 101 + (id % 2)::int, birth_year = NULL",
    );
    run(
        &mut kit,
        "UPDATE card SET birthday = 229 WHERE id = (SELECT min(id) FROM card)",
    );
    let told = |kit: &mut Kit, from: &str, to: &str| {
        let asked = || contacts::api::api::birthdays(from.to_owned(), to.to_owned());
        kit.app.run(asked).expect("birthdays")
    };
    let all = told(&mut kit, "2025-12-31", "2026-01-02");
    assert_eq!(all.len(), PEOPLE - 1);
    let days: Vec<_> = all.iter().map(|one| (&one.date, &one.name)).collect();
    assert!(days.is_sorted());
    assert_eq!(told(&mut kit, "2026-02-28", "2026-02-28").len(), 1);
}

#[test]
fn birthdays_come_in_pages_that_fit_and_none_is_missing_or_told_twice() {
    const MOST: usize = 512 * 1024;
    let mut kit = crowd();
    let long = || {
        statement("UPDATE card SET birthday = 101, name = uid || $1")
            .bind("x".repeat(450))
            .execute()
    };
    kit.app.run(long).expect("long names");
    let (from, to) = ("2026-01-01", "2026-01-02");
    let first = || contacts::api::api::birthdays(from.to_owned(), to.to_owned());
    let first = kit.app.run(first).expect("birthdays");
    assert!(first.iter().map(|one| one.name.len()).sum::<usize>() < MOST);
    let (mut uids, mut next, mut pages) = (Vec::new(), None, 0);
    loop {
        let asked = next.take();
        let page = || contacts::api::api::birthdays_from(from.to_owned(), to.to_owned(), asked);
        let page = kit.app.run(page).expect("a page");
        assert!(
            page.birthdays
                .iter()
                .map(|one| one.name.len())
                .sum::<usize>()
                < MOST
        );
        uids.extend(page.birthdays.into_iter().map(|one| one.uid));
        pages += 1;
        next = page.next;
        if next.is_none() {
            break;
        }
    }
    assert!(pages > 1, "{pages}");
    assert_eq!(
        uids[..first.len()],
        first.iter().map(|one| one.uid.clone()).collect::<Vec<_>>()
    );
    uids.sort();
    uids.dedup();
    assert_eq!(uids.len(), PEOPLE);
    let odd =
        || contacts::api::api::birthdays_from(from.to_owned(), to.to_owned(), Some("x".to_owned()));
    assert!(kit.app.run(odd).is_err());
}
