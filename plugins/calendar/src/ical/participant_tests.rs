#![allow(clippy::unwrap_used)]

use super::model::ParticipationStatus;
use super::read::participants;
use super::tree::{Node, parse};
use super::write::apply_participants;

const ANNA: &str = "anna@example.org";

fn event(people: &str) -> Node {
    let data = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:x\r\n{people}END:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let calendar = parse(&data).unwrap();
    calendar.nodes().next().unwrap().clone()
}

#[test]
fn whoever_organizes_takes_part_unless_they_say_otherwise() {
    let organizer = "ORGANIZER;CN=Anna:mailto:anna@example.org\r\n";
    let status = |node: &Node| participants(node)[ANNA].participation_status;

    assert_eq!(status(&event(organizer)), ParticipationStatus::Accepted);
    let away = format!("{organizer}ATTENDEE;PARTSTAT=DECLINED:mailto:anna@example.org\r\n");
    assert_eq!(status(&event(&away)), ParticipationStatus::Declined);
}

#[test]
fn an_organizer_listed_as_a_guest_stays_one_of_each() {
    let mut node = event(
        "ORGANIZER;CN=Anna:mailto:anna@example.org\r\nATTENDEE;CN=Anna;PARTSTAT=ACCEPTED:mailto:anna@example.org\r\n",
    );
    let mut wanted = participants(&node);
    wanted.get_mut(ANNA).unwrap().participation_status = ParticipationStatus::Tentative;

    apply_participants(&mut node, &wanted);

    assert_eq!(node.all("ORGANIZER").count(), 1);
    assert_eq!(
        node.all("ORGANIZER").next().unwrap().param("PARTSTAT"),
        None
    );
    let guest = node.all("ATTENDEE").next().unwrap();
    assert_eq!(guest.param("PARTSTAT"), Some("TENTATIVE"));
}
