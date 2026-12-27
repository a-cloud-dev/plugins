use acloud::Timestamp;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

use crate::common::World;
use crate::common::stamp;

const KIB: usize = 1024;
const MIB: usize = 1024 * KIB;
const HEAD: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nDTSTART:19701025T030000\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n";
const FOOT: &str = "END:VCALENDAR\r\n";

fn lines(text: &str) -> String {
    let bytes: Vec<&[u8]> = text.as_bytes().chunks(74).collect();
    let texts = bytes.into_iter().map(String::from_utf8_lossy);
    texts.collect::<Vec<_>>().join("\r\n ")
}

fn event(uid: &str, letters: usize, more: &str) -> String {
    let told = lines(&format!("DESCRIPTION:{}", "x".repeat(letters)));
    format!(
        "BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART;TZID=Europe/Berlin:20270302T090000\r\nDURATION:PT1H\r\nSUMMARY:Lesson {uid}\r\n{more}{told}\r\nEND:VEVENT\r\n"
    )
}

fn file(bytes: usize, letters: usize, middle: &str) -> (String, usize) {
    let series = event("series", 10, "RRULE:FREQ=WEEKLY;COUNT=5\r\n");
    let moved = event(
        "series",
        10,
        "RECURRENCE-ID;TZID=Europe/Berlin:20270309T090000\r\n",
    );
    let mut text = format!("{HEAD}{series}");
    let mut count = 1;
    let mut middle = Some(middle);
    while text.len() < bytes {
        if text.len() > bytes / 2 {
            text.push_str(middle.take().unwrap_or_default());
        }
        text.push_str(&event(&format!("e{count}"), letters, ""));
        count += 1;
    }
    text.push_str(&moved);
    text.push_str(FOOT);
    (text, count)
}

#[derive(Debug, Default, PartialEq)]
struct Sum {
    added: u64,
    updated: u64,
    skipped: u64,
    broken: u64,
    large: u64,
    nameless: u64,
}

impl Sum {
    fn add(&mut self, done: &Value) {
        let count = |name: &str| done[name].as_u64().unwrap();
        let why = |name: &str| done["why"][name].as_u64().unwrap();
        self.added += count("added");
        self.updated += count("updated");
        self.skipped += count("skipped");
        self.broken += why("broken");
        self.large += why("large");
        self.nameless += why("nameless");
    }
}

impl World {
    fn sending(&mut self, path: &str, text: &str, input: &Value) -> Value {
        let mut stand_ins = self.app.stand_ins();
        stand_ins.attach("load.ics", "text/calendar", text.as_bytes());
        drop(stand_ins);
        let answer = self.call(Method::Post, path, input);
        assert!(answer.to_string().len() < MIB && input.to_string().len() < 256 * KIB);
        answer
    }

    fn laid_out(&mut self, calendar: &str, text: &str) -> Value {
        let path = format!("/calendars/{calendar}/import/plan");
        self.sending(&path, text, &json!({}))
    }

    fn part(&mut self, calendar: &str, text: &str, plan: &Value, at: usize) -> Value {
        let path = format!("/calendars/{calendar}/import/part");
        let input = json!({"zones": plan["zones"], "spans": plan["parts"][at]});
        self.sending(&path, text, &input)
    }

    fn bring(&mut self, calendar: &str, text: &str) -> Sum {
        let mut sum = Sum::default();
        let plan = self.laid_out(calendar, text);
        sum.add(&plan["done"]);
        for at in 0..plan["parts"].as_array().unwrap().len() {
            sum.add(&self.part(calendar, text, &plan, at));
        }
        sum
    }
}

fn comes_whole(bytes: usize, letters: usize) {
    let mut w = World::new();
    let own = w.own();
    let (text, count) = file(bytes, letters, "");

    let first = w.bring(&own, &text);
    assert_eq!((first.added, first.skipped), (count as u64, 0));
    let again = w.bring(&own, &text);
    assert_eq!((again.added, again.updated), (0, count as u64));

    let out = w.exported(Some(&own));
    let out = String::from_utf8(out).unwrap();
    assert_eq!(out.matches("BEGIN:VEVENT").count(), count + 1);
    assert_eq!(out.matches("BEGIN:VTIMEZONE").count(), 1);
    assert_eq!(out.matches("RECURRENCE-ID").count(), 1);
    assert!(out.starts_with("BEGIN:VCALENDAR") && out.ends_with("END:VCALENDAR\r\n"));
    let mut other = World::new();
    let own = other.own();
    assert_eq!(other.bring(&own, &out).added, count as u64);
}

#[test]
fn a_file_of_400_kib_comes_whole_and_twice_makes_nothing_double() {
    comes_whole(400 * KIB, 300);
}

#[test]
fn a_file_of_1_mib_comes_whole() {
    comes_whole(MIB, 300);
}

#[test]
fn a_file_of_5_mib_comes_whole() {
    comes_whole(5 * MIB, 2_000);
}

#[test]
fn a_file_of_15_mib_comes_whole() {
    let mut w = World::new();
    let own = w.own();
    let (text, count) = file(15 * MIB, 6_000, "");

    let done = w.bring(&own, &text);

    assert_eq!((done.added, done.skipped), (count as u64, 0));
    let out = w.exported(Some(&own));
    let out = String::from_utf8(out).unwrap();
    assert_eq!(out.matches("BEGIN:VEVENT").count(), count + 1);
}

#[test]
fn what_cannot_be_read_is_left_out_and_said_and_the_rest_comes() {
    let mut w = World::new();
    let own = w.own();
    let torn = "BEGIN:VEVENT\r\nUID:torn\r\nDTSTART:20270302T090000Z\r\nSUMMARY:No end\r\n";
    let bad =
        "BEGIN:VEVENT\r\nUID:bad\r\nDTSTART:20270302T090000Z\r\nSUMMARY no colon\r\nEND:VEVENT\r\n";
    let undated = "BEGIN:VEVENT\r\nUID:undated\r\nDTSTART:never\r\nEND:VEVENT\r\n";
    let nameless = "BEGIN:VEVENT\r\nDTSTART:20270302T090000Z\r\nEND:VEVENT\r\n";
    let (text, count) = file(600 * KIB, 300, &format!("{torn}{bad}{undated}{nameless}"));

    let done = w.bring(&own, &text);

    assert_eq!((done.added, done.skipped), (count as u64, 4));
    assert_eq!((done.broken, done.nameless, done.large), (3, 1, 0));
}

#[test]
fn a_very_long_description_comes_and_one_beyond_reason_is_left_out_and_said() {
    let mut w = World::new();
    let own = w.own();
    let long = event("long", 700 * KIB, "") + &event("endless", 2 * MIB, "");
    let (text, count) = file(4 * MIB, 2_000, &long);

    let done = w.bring(&own, &text);

    assert_eq!((done.added, done.skipped), (count as u64 + 1, 1));
    assert_eq!(done.large, 1);
}

#[test]
fn an_import_that_was_stopped_goes_on_with_the_same_file() {
    let mut w = World::new();
    let own = w.own();
    let (text, count) = file(3 * MIB, 2_000, "");
    let plan = w.laid_out(&own, &text);
    let first = w.part(&own, &text, &plan, 0);
    let there = first["added"].as_u64().unwrap();
    assert!(there > 0 && there < count as u64);

    let done = w.bring(&own, &text);

    assert_eq!((done.added, done.updated), (count as u64 - there, there));
}

#[test]
fn a_table_is_given_in_pieces_and_no_letter_is_torn() {
    let mut w = World::new();
    let own = w.own();
    let table = format!(
        "Subject,Start Date\n{}",
        "Übung ä,1.3.2027\n".repeat(80_000)
    );
    let told = w.laid_out(&own, &table);
    assert_eq!(told["isCalendar"], json!(false));

    let mut read = String::new();
    let mut next = Some(0);
    while let Some(from) = next {
        w.app
            .stand_ins()
            .attach("club.csv", "text/csv", table.as_bytes());
        let piece = w.call(Method::Post, "/import/text", &json!({"from": from}));
        assert!(piece.to_string().len() < MIB);
        read.push_str(piece["text"].as_str().unwrap());
        next = piece["next"].as_u64();
    }
    assert!(read == table);
}

#[test]
fn a_file_beyond_16_mib_is_refused_and_so_is_none() {
    let mut w = World::new();
    let own = w.own();
    let path = format!("/calendars/{own}/import/plan");
    assert!(w.refused(Method::Post, &path, &json!({})));
    let large = "x".repeat(16 * MIB + 1);
    w.app
        .stand_ins()
        .attach("load.ics", "text/calendar", large.as_bytes());
    assert!(w.refused(Method::Post, &path, &json!({})));
}

#[test]
fn a_part_reads_only_so_much_and_only_for_who_may_write() {
    let mut w = World::new();
    let own = w.own();
    let (text, _) = file(3 * MIB, 2_000, "");
    let path = format!("/calendars/{own}/import/part");
    let greedy = json!({"zones": [], "spans": [[0, text.len()]]});
    w.app
        .stand_ins()
        .attach("load.ics", "text/calendar", text.as_bytes());
    assert!(w.refused(Method::Post, &path, &greedy));
    let backwards = json!({"zones": [], "spans": [[500, 0], [99_999_999, 100_000_000]]});
    assert_eq!(w.sending(&path, &text, &backwards)["added"], 0);
    w.act(crate::common::BEN);
    w.app
        .stand_ins()
        .attach("load.ics", "text/calendar", text.as_bytes());
    assert!(w.refused(Method::Post, &path, &json!({"zones": [], "spans": []})));
}

#[test]
fn many_long_events_and_tasks_and_an_endless_one_still_open_the_app() {
    let mut w = World::new();
    let own = w.own();
    let today = Timestamp::now().unix_seconds();
    let day = stamp(today)[..8].to_owned();
    let near = |text: String| text.replace("20270302", &day);
    let task = |at: usize| {
        let told = lines(&format!("DESCRIPTION:{}", "y".repeat(4_000)));
        format!("BEGIN:VTODO\r\nUID:t{at}\r\nSUMMARY:Task\r\n{told}\r\nEND:VTODO\r\n")
    };
    let events: String = (0..450)
        .map(|at| near(event(&format!("e{at}"), 3_000, "")))
        .collect();
    let endless = near(event("endless", 800 * KIB, ""));
    let tasks: String = (0..450).map(task).collect();
    let text = format!("{HEAD}{events}{endless}{tasks}{FOOT}");
    assert_eq!(w.bring(&own, &text).added, 901);

    let screen = w.page("/").to_string().len();
    assert!((400 * KIB..1_000_000).contains(&screen), "{screen}");

    let mut seen = 0;
    let around = format!("/events?from={}&to={}", today - 172_800, today + 172_800);
    let mut address = around.clone();
    loop {
        let page = w.read(&address);
        assert!(page.to_string().len() < 700_000);
        seen += page["events"].as_array().unwrap().len();
        let Some(next) = page["next"].as_str() else {
            break;
        };
        address = format!("{around}&after={next}");
    }
    assert_eq!(seen, 451);
}
