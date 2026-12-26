use super::scheduling::*;
use crate::common::{ANNA, BEN, MIA};

const FRIEND: &str = "mailto:friend@outside.example";

#[test]
fn guests_from_outside_get_a_mail_when_a_phone_writes_the_meeting() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &planned("plan", ANNAS, &[BENS, OUTSIDE]));

    let first = w.sent();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].to, ["eve@outside.example"]);
    assert!(first[0].file.contains("METHOD:REQUEST"));

    let same = w.held(ANNA, "plan");
    w.save(ANNA, "plan", &same);
    assert!(w.sent().is_empty());

    let more = format!("ATTENDEE;PARTSTAT=NEEDS-ACTION:{FRIEND}\r\nEND:VEVENT");
    let larger = same.replace("END:VEVENT", &more);
    w.save(ANNA, "plan", &larger);
    let second = w.sent();
    let asked = second
        .iter()
        .filter(|mail| mail.to == ["friend@outside.example"]);
    assert_eq!(asked.count(), 1);

    assert_eq!(w.dav("DELETE", &alike(ANNA, "plan"), &[], "").status, 204);
    let last = w.sent();
    assert!(!last.is_empty());
    assert!(last.iter().all(|mail| mail.file.contains("METHOD:CANCEL")));
}

#[test]
fn a_phone_mails_nobody_about_the_past_or_for_somebody_else() {
    let mut w = with_addresses();
    let own = w.own();
    let past = planned("past", ANNAS, &[OUTSIDE]).replace("20270602", "20200602");
    w.save(ANNA, "past", &past);
    assert!(w.sent().is_empty());

    w.save(MIA, "forged", &planned("forged", ANNAS, &[OUTSIDE]));
    assert!(w.sent().is_empty());

    w.act(ANNA);
    w.share(&own, "edit");
    w.act(BEN);
    let shared = "/remote.php/dav/calendars/ben/personal_shared_by_anna/theirs.ics";
    let theirs = planned("theirs", BENS, &[OUTSIDE]);
    assert_eq!(w.dav("PUT", shared, TEXT, &theirs).status, 201);
    assert!(w.sent().is_empty());
}

#[test]
fn a_refused_write_mails_nobody() {
    let mut w = with_addresses();
    w.act(ANNA);
    let head = [TEXT[0], ("if-match", "\"wrong\"")];
    let data = planned("plan", ANNAS, &[OUTSIDE]);

    let reply = w.dav("PUT", &alike(ANNA, "plan"), &head, &data);

    assert_eq!(reply.status, 412);
    assert!(w.sent().is_empty());
}

#[test]
fn an_answer_from_a_phone_reaches_an_organizer_outside() {
    let mut w = with_addresses();
    let invited = planned("theirs", OUTSIDE, &[ANNAS]);
    w.save(ANNA, "theirs", &invited);
    assert!(w.sent().is_empty());

    w.answer(ANNA, "theirs", ANNAS, "ACCEPTED");
    let said = w.sent();
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].to, ["eve@outside.example"]);
    assert!(said[0].file.contains("METHOD:REPLY"));
    assert!(said[0].file.contains("PARTSTAT=ACCEPTED"));

    let same = w.held(ANNA, "theirs");
    w.save(ANNA, "theirs", &same.replace("Event theirs", "My words"));
    assert!(w.sent().is_empty());

    let gone = w.dav("DELETE", &alike(ANNA, "theirs"), &[], "");
    assert_eq!(gone.status, 204);
    let last = w.sent();
    assert_eq!(last.len(), 1);
    assert!(last[0].file.contains("PARTSTAT=DECLINED"));
}

#[test]
fn an_answer_from_a_phone_inside_sends_no_mail() {
    let mut w = with_addresses();
    w.save(BEN, "plan", &planned("plan", BENS, &[ANNAS]));
    w.sent();

    w.answer(ANNA, "plan", ANNAS, "ACCEPTED");

    assert!(w.sent().is_empty());
    assert!(w.held(BEN, "plan").contains("PARTSTAT=ACCEPTED"));
}
