use acloud::serde_json::{Value, json};

use crate::common::*;
use crate::dav::scheduling::{ANNAS, BENS, MIAS, OUTSIDE, alike, with_addresses};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const AT: i64 = 1_803_974_400;

impl World {
    fn taken_by(&mut self, person: &str, more: &str) -> Vec<(i64, i64)> {
        let asked = format!("/busy?people={person}&from={MARCH}&to={APRIL}{more}");
        let found = self.read(&asked);
        assert_eq!(found[0]["visible"], true, "{found}");
        let hours = |span: &Value| {
            let of = |edge: &str| (span[edge].as_i64().unwrap_or_default() / 1000 - AT) / 3600;
            (of("startMs"), of("endMs"))
        };
        let spans = found[0]["intervals"].as_array().cloned();
        spans.unwrap_or_default().iter().map(hours).collect()
    }

    fn with_and_without(&mut self, person: &str, event: &str) -> [Vec<(i64, i64)>; 2] {
        let without = self.taken_by(person, "");
        [
            self.taken_by(person, &format!("&event={event}&at={AT}")),
            without,
        ]
    }

    fn all_share_their_times_with_ben(&mut self) {
        for who in [ANNA, MIA] {
            self.act(who);
            let own = self.own();
            self.share_with(BEN.0, &own, "busy");
        }
        self.act(ANNA);
    }

    fn meets(&mut self, guests: &[&str], may_see: bool) -> Value {
        let own = self.own();
        let mut wanted = with_guests(self, "Talk", guests);
        wanted["guestsMaySee"] = json!(may_see);
        self.create(&own, wanted, json!([]))
    }

    fn put_as(&mut self, who: (&str, &str), uid: &str, organizer: &str, guests: &[&str]) -> String {
        self.act(who);
        let guests: String = guests
            .iter()
            .map(|guest| format!("ATTENDEE;PARTSTAT=ACCEPTED:{guest}\r\n"))
            .collect();
        let data = format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270302T080000Z\r\nDTEND:20270302T090000Z\r\nSUMMARY:Forged\r\nORGANIZER:{organizer}\r\n{guests}END:VEVENT\r\nEND:VCALENDAR\r\n"
        );
        let reply = self.dav(
            "PUT",
            &alike(who, uid),
            &[("content-type", "text/calendar")],
            &data,
        );
        assert!(matches!(reply.status, 201 | 204), "{}", reply.status);
        format!("{}/{uid}", self.own())
    }
}

fn uid(event: &Value) -> String {
    event["uid"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn the_meeting_asked_about_does_not_count_as_taken_not_even_between_others() {
    let mut w = World::new();
    w.act(BEN);
    let theirs = w.own();
    w.share_with(ANNA.0, &theirs, "busy");
    for start in ["2027-03-02T08:00:00", "2027-03-02T10:00:00"] {
        let mut maybe = fields("Maybe", start);
        maybe["status"] = json!("tentative");
        w.create(&theirs, maybe, json!([]));
    }
    w.act(ANNA);
    let own = w.own();
    let mut meeting = with_guests(&mut w, "Talk", &[BEN.0]);
    meeting["start"] = json!("2027-03-02T09:00:00");
    let made = w.create(&own, meeting, json!([]));
    let at = AT;
    let mut spans = |more: &str| {
        let found = w.read(&format!("/busy?people=ben&from={MARCH}&to={APRIL}{more}"));
        let spans = found[0]["intervals"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let hours = |span: &Value| {
            let of = |edge: &str| (span[edge].as_i64().unwrap_or_default() / 1000 - at) / 3600;
            (of("startMs"), of("endMs"))
        };
        spans.iter().map(hours).collect::<Vec<_>>()
    };
    let id = made["id"].as_str().unwrap_or_default().to_owned();
    let uid = made["uid"].as_str().unwrap_or_default().to_owned();

    assert_eq!(spans(""), [(-1, 2)]);
    assert_eq!(spans(&format!("&event={id}&at={at}")), [(-1, 0), (1, 2)]);
    assert_eq!(spans(&format!("&event={id}&at={}", at + 60)), [(-1, 2)]);
    assert_eq!(spans(&format!("&event={theirs}/{uid}&at={at}")), [(-1, 2)]);
    assert_eq!(spans(&format!("&event=nothing&at={at}")), [(-1, 2)]);
}

#[test]
fn a_guest_who_may_see_the_others_finds_a_time_without_the_meeting() {
    let mut w = with_addresses();
    w.all_share_their_times_with_ben();
    let made = w.meets(&[BEN.0, MIA.0], true);
    w.act(BEN);
    let event = format!("{}/{}", w.own(), uid(&made));

    for person in ["mia", "anna", "me"] {
        assert_eq!(
            w.with_and_without(person, &event),
            [vec![], vec![(0, 1)]],
            "{person}"
        );
    }
}

#[test]
fn a_hidden_guest_list_is_not_given_away_by_free_times() {
    let mut w = with_addresses();
    w.all_share_their_times_with_ben();
    let made = w.meets(&[BEN.0, MIA.0], false);
    w.act(BEN);
    let event = format!("{}/{}", w.own(), uid(&made));

    assert_eq!(w.with_and_without("mia", &event), [[(0, 1)], [(0, 1)]]);
    assert_eq!(w.with_and_without("anna", &event), [vec![], vec![(0, 1)]]);
    assert_eq!(w.with_and_without("me", &event), [vec![], vec![(0, 1)]]);
}

#[test]
fn a_forged_event_tells_nothing_about_the_meetings_of_others() {
    for organizer in [BENS, ANNAS] {
        let mut w = with_addresses();
        w.all_share_their_times_with_ben();
        let made = w.meets(&[MIA.0], true);
        let event = w.put_as(BEN, &uid(&made), organizer, &[BENS, MIAS]);

        for person in ["mia", "anna"] {
            let [with, without] = w.with_and_without(person, &event);
            assert_eq!(
                (&with, &without),
                (&vec![(0, 1)], &vec![(0, 1)]),
                "{person} {organizer}"
            );
        }
    }
}

#[test]
fn a_guest_who_writes_others_into_the_own_copy_learns_nothing_of_a_hidden_list() {
    let mut w = with_addresses();
    w.all_share_their_times_with_ben();
    let made = w.meets(&[BEN.0, MIA.0], false);
    let event = w.put_as(BEN, &uid(&made), ANNAS, &[BENS, MIAS]);

    assert_eq!(w.with_and_without("mia", &event), [[(0, 1)], [(0, 1)]]);
}

#[test]
fn whoever_reads_the_event_of_the_organizer_finds_a_time_without_it() {
    let mut w = with_addresses();
    w.all_share_their_times_with_ben();
    let own = w.own();
    w.share_with(BEN.0, &own, "view");
    let made = w.meets(&[MIA.0], false);
    w.act(BEN);
    let event = format!("{own}/{}", uid(&made));

    for person in ["mia", "anna"] {
        let [with, without] = w.with_and_without(person, &event);
        assert_eq!((with, without), (vec![], vec![(0, 1)]), "{person}");
    }
}

#[test]
fn of_a_meeting_from_outside_only_the_own_time_is_left_out() {
    let mut w = with_addresses();
    w.all_share_their_times_with_ben();
    let guests = [BENS, MIAS];
    w.put_as(MIA, "outside-1", OUTSIDE, &guests);
    let event = w.put_as(BEN, "outside-1", OUTSIDE, &guests);

    assert_eq!(w.with_and_without("me", &event), [vec![], vec![(0, 1)]]);
    assert_eq!(w.with_and_without("mia", &event), [[(0, 1)], [(0, 1)]]);
}
