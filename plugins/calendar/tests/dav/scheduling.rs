use super::{Reply, count, event};
use crate::common::{ANNA, BEN, MIA, World};

const ANNAS: &str = "mailto:anna@example.org";
const BENS: &str = "mailto:ben@example.org";
const MIAS: &str = "mailto:mia@example.org";
const OUTSIDE: &str = "mailto:eve@outside.example";
const BEN_BY_PATH: &str = "/remote.php/dav/principals/users/ben/";
const MIA_BY_NAME: &str = "principal:principals/users/mia";
const TEXT: &[(&str, &str)] = &[("content-type", "text/calendar")];

fn planned(uid: &str, organizer: &str, guests: &[&str]) -> String {
    let guests: String = guests
        .iter()
        .map(|guest| format!("ATTENDEE;PARTSTAT=NEEDS-ACTION:{guest}\r\n"))
        .collect();
    event(
        uid,
        "20270602T090000Z",
        &format!("ORGANIZER:{organizer}\r\nATTENDEE;PARTSTAT=ACCEPTED:{organizer}\r\n{guests}"),
    )
}

fn alike(who: (&str, &str), uid: &str) -> String {
    format!("/remote.php/dav/calendars/{}/personal/{uid}.ics", who.0)
}

fn status_of(data: &str, address: &str) -> String {
    let line = data
        .lines()
        .find(|line| line.starts_with("ATTENDEE") && line.ends_with(&format!(":{address}")));
    let status = line.and_then(|line| line.split_once("PARTSTAT="));
    status.map_or_else(String::new, |(_, rest)| {
        rest.split([';', ':']).next().unwrap().to_owned()
    })
}

fn answered(data: &str, address: &str, status: &str) -> String {
    let before = format!("PARTSTAT={}", status_of(data, address));
    data.lines()
        .map(|line| {
            let is_mine = line.starts_with("ATTENDEE") && line.ends_with(&format!(":{address}"));
            let line = if is_mine {
                line.replace(&before, &format!("PARTSTAT={status}"))
            } else {
                line.to_owned()
            };
            format!("{line}\r\n")
        })
        .collect()
}

fn with_addresses() -> World {
    let mut w = World::new();
    for (person, address) in [(ANNA.0, ANNAS), (BEN.0, BENS), (MIA.0, MIAS)] {
        let address = address.trim_start_matches("mailto:");
        w.app.stand_ins().confirm_address(person, address);
    }
    w
}

impl World {
    fn save(&mut self, who: (&str, &str), uid: &str, data: &str) {
        self.act(who);
        let reply = self.dav("PUT", &alike(who, uid), TEXT, data);
        assert!(matches!(reply.status, 201 | 204), "{}", reply.text());
    }

    fn copy(&mut self, who: (&str, &str), uid: &str) -> Option<String> {
        self.act(who);
        let reply = self.dav("GET", &alike(who, uid), &[], "");
        (reply.status == 200).then(|| reply.text().replace("\r\n ", ""))
    }

    fn held(&mut self, who: (&str, &str), uid: &str) -> String {
        self.copy(who, uid).expect("the event")
    }

    fn answer(&mut self, who: (&str, &str), uid: &str, address: &str, status: &str) {
        let copy = self.held(who, uid);
        self.save(who, uid, &answered(&copy, address, status));
    }

    fn inbox(&mut self, who: (&str, &str), method: &str) -> usize {
        self.act(who);
        let inbox = format!("/remote.php/dav/calendars/{}/inbox/", who.0);
        count(&self.propfind(&inbox, "1", ""), &format!("method={method}"))
    }

    fn told(&mut self) -> Vec<Vec<String>> {
        let told = std::mem::take(&mut self.app.stand_ins().notifications);
        told.into_iter().map(|(people, _)| people).collect()
    }

    fn ask(&mut self, who: (&str, &str), body: &str) -> (u16, String) {
        self.act(who);
        let outbox = format!("/remote.php/dav/calendars/{}/outbox/", who.0);
        let reply = self.dav("POST", &outbox, TEXT, body);
        (reply.status, reply.text())
    }
}

#[test]
fn an_invitation_reaches_people_and_says_who_was_not_told() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &planned("plan", ANNAS, &[BENS, OUTSIDE]));

    let mine = w.held(ANNA, "plan");
    assert!(mine.contains("SCHEDULE-STATUS=1.2"), "{mine}");
    let outside = mine.lines().find(|line| line.ends_with(OUTSIDE)).unwrap();
    assert!(outside.contains("SCHEDULE-STATUS=5.1"), "{outside}");
    assert!(outside.contains("X-ACLOUD-NOT-NOTIFIED=TRUE"), "{outside}");
    let copy = w.held(BEN, "plan");
    assert_eq!(status_of(&copy, BENS), "NEEDS-ACTION");
    assert!(copy.contains("SUMMARY:Event plan"), "{copy}");
    assert_eq!(w.inbox(BEN, "REQUEST"), 1);
    assert_eq!(w.inbox(ANNA, "REQUEST"), 0);
    assert_eq!(w.told(), [[BEN.0]]);
}

#[test]
fn an_answer_reaches_the_organizer_and_nothing_loops() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &planned("plan", ANNAS, &[BENS]));
    w.told();

    w.answer(BEN, "plan", BENS, "ACCEPTED");

    let boss = w.held(ANNA, "plan");
    assert_eq!(status_of(&boss, BENS), "ACCEPTED");
    assert_eq!((w.inbox(ANNA, "REPLY"), w.inbox(BEN, "REQUEST")), (1, 1));
    assert_eq!(w.told(), [[ANNA.0]]);
    w.answer(BEN, "plan", BENS, "DECLINED");
    let boss = w.held(ANNA, "plan");
    assert_eq!(status_of(&boss, BENS), "DECLINED");
}

#[test]
fn whoever_deletes_the_invitation_declines_it() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &planned("plan", ANNAS, &[BENS]));
    w.act(BEN);

    assert_eq!(w.dav("DELETE", &alike(BEN, "plan"), &[], "").status, 204);

    let boss = w.held(ANNA, "plan");
    assert_eq!(status_of(&boss, BENS), "DECLINED");
}

#[test]
fn changes_and_the_end_of_a_meeting_reach_the_guests() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &planned("plan", ANNAS, &[BENS]));
    w.answer(BEN, "plan", BENS, "ACCEPTED");
    let alarm = "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT";
    let own = w.held(BEN, "plan").replace("END:VEVENT", alarm);
    w.save(BEN, "plan", &own);

    let moved = w
        .held(ANNA, "plan")
        .replace("20270602T090000Z", "20270603T110000Z")
        .replace("SUMMARY:Event plan", "SUMMARY:Moved");
    w.save(ANNA, "plan", &moved);

    let copy = w.held(BEN, "plan");
    assert!(copy.contains("SUMMARY:Moved") && copy.contains("DTSTART:20270603T110000Z"));
    assert_eq!(status_of(&copy, BENS), "NEEDS-ACTION");
    assert_eq!(count(&copy, "BEGIN:VALARM"), 1, "{copy}");
    assert_eq!(count(&w.held(ANNA, "plan"), "BEGIN:VALARM"), 0);
    assert_eq!(w.inbox(BEN, "REQUEST"), 2);

    w.act(ANNA);
    assert_eq!(w.dav("DELETE", &alike(ANNA, "plan"), &[], "").status, 204);
    assert!(w.held(BEN, "plan").contains("STATUS:CANCELLED"));
    assert_eq!(w.inbox(BEN, "CANCEL"), 1);
}

#[test]
fn a_guest_invites_nobody() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &planned("plan", ANNAS, &[BENS]));
    w.told();
    let more = format!("ATTENDEE:{OUTSIDE}\r\nATTENDEE:{MIAS}\r\nEND:VEVENT");
    let sneaky = w.held(BEN, "plan").replace("END:VEVENT", &more);

    w.save(BEN, "plan", &sneaky);

    assert!(w.copy(MIA, "plan").is_none() && w.told().is_empty());
    assert!(!w.held(ANNA, "plan").contains(MIAS));
}

#[test]
fn a_guest_taken_off_the_list_sees_the_series_cancelled() {
    let mut w = with_addresses();
    let weekly = planned("series", ANNAS, &[BENS])
        .replace("SUMMARY", "RRULE:FREQ=WEEKLY;COUNT=6\r\nSUMMARY");
    w.save(ANNA, "series", &weekly);
    let without: String = w
        .held(ANNA, "series")
        .split_inclusive("\r\n")
        .filter(|line| !line.contains(BENS))
        .collect();

    w.save(ANNA, "series", &without);

    assert!(w.held(BEN, "series").contains("STATUS:CANCELLED"));
    assert_eq!(w.inbox(BEN, "CANCEL"), 1);
}

#[test]
fn nobody_invites_or_answers_in_the_name_of_others() {
    let mut w = with_addresses();
    w.save(MIA, "forged", &planned("forged", ANNAS, &[BENS]));
    assert!(w.copy(BEN, "forged").is_none());
    assert_eq!(w.inbox(BEN, "REQUEST"), 0);

    w.save(BEN, "mine", &event("mine", "20270602T090000Z", ""));
    w.save(MIA, "mine", &planned("mine", MIAS, &[BENS]));
    let kept = w.held(BEN, "mine");
    assert!(!kept.contains("ORGANIZER"), "{kept}");

    w.save(ANNA, "real", &planned("real", ANNAS, &[BENS]));
    let fake = planned("real", ANNAS, &[MIAS]);
    w.save(MIA, "real", &answered(&fake, MIAS, "ACCEPTED"));
    let copy = w.held(BEN, "real");
    let others = format!("ATTENDEE;PARTSTAT=ACCEPTED:{MIAS}\r\nEND:VEVENT");
    w.save(BEN, "real", &copy.replace("END:VEVENT", &others));
    let boss = w.held(ANNA, "real");
    assert!(!boss.contains(MIAS), "{boss}");
    assert_eq!(status_of(&boss, BENS), "NEEDS-ACTION");
}

#[test]
fn guests_chosen_by_name_are_invited_and_answer() {
    let mut w = World::new();
    let anna = "principal:principals/users/anna";
    let nobody = "principal:principals/users/nobody";
    let guests = [BEN_BY_PATH, MIA_BY_NAME, nobody];
    w.save(ANNA, "plan", &planned("plan", anna, &guests));

    for (who, address) in [(BEN, BEN_BY_PATH), (MIA, MIA_BY_NAME)] {
        assert_eq!(status_of(&w.held(who, "plan"), address), "NEEDS-ACTION");
        w.answer(who, "plan", address, "ACCEPTED");
        assert_eq!(status_of(&w.held(ANNA, "plan"), address), "ACCEPTED");
    }
    let mine = w.held(ANNA, "plan");
    let unknown = mine.lines().find(|line| line.ends_with(nobody)).unwrap();
    assert!(unknown.contains("X-ACLOUD-NOT-NOTIFIED=TRUE"), "{unknown}");
}

#[test]
fn a_phone_finds_its_inbox() {
    let mut w = with_addresses();
    w.act(BEN);
    let inbox = w.propfind("/remote.php/dav/calendars/ben/inbox/", "0", "");
    assert!(inbox.contains("schedule-inbox"), "{inbox}");
}

fn question(guests: &[&str]) -> String {
    let guests: String = guests
        .iter()
        .map(|guest| format!("ATTENDEE:{guest}\r\n"))
        .collect();
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VFREEBUSY\r\nDTSTART:20270601T000000Z\r\nDTEND:20270608T000000Z\r\nORGANIZER:{BENS}\r\n{guests}END:VFREEBUSY\r\nEND:VCALENDAR\r\n"
    )
}

#[test]
fn the_outbox_answers_only_when_somebody_is_free() {
    let mut w = with_addresses();
    let own = w.own();
    for (uid, extra) in [
        ("busy", ""),
        ("free", "TRANSP:TRANSPARENT\r\n"),
        ("gone", "STATUS:CANCELLED\r\n"),
        ("maybe", "STATUS:TENTATIVE\r\n"),
    ] {
        let data =
            event(uid, "20270602T090000Z", extra).replace("DTEND:20270602T09", "DTEND:20270602T10");
        w.save(ANNA, uid, &data);
    }
    let invite = question(&[ANNAS]).replace("VFREEBUSY", "VEVENT");
    assert_eq!(w.ask(BEN, &invite).0, 403);
    let wanted = question(&[ANNAS, "mailto:nobody@example.org"]);
    let (status, hidden) = w.ask(BEN, &wanted);
    assert_eq!(status, 200);
    assert!(hidden.contains("3.8;No authority") && hidden.contains("3.7;Invalid calendar user"));
    assert!(!hidden.contains("FREEBUSY;"), "{hidden}");

    w.act(ANNA);
    w.share(&own, "busy");
    let (_, shown) = w.ask(BEN, &wanted);

    let hour = "20270602T090000Z/20270602T100000Z";
    assert!(shown.contains(&format!("FBTYPE=BUSY:{hour}")), "{shown}");
    assert!(shown.contains(&format!("FBTYPE=BUSY-TENTATIVE:{hour}")));
    assert_eq!(count(&shown, "FREEBUSY;FBTYPE"), 2, "{shown}");
    assert!(!shown.contains("Event busy"));
    let long = wanted.replace("DTEND:20270608", "DTEND:20290608");
    assert_eq!(w.ask(BEN, &long).0, 400);
}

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
