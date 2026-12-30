use crate::common::*;
use crate::dav::Reply;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

const TEAM: &str = "principal:principals/groups/team";
const PERSONAL: &str = "/remote.php/dav/calendars/anna/personal/";

fn with_team() -> World {
    let mut w = World::new();
    w.app
        .stand_ins()
        .add_group("team", "Team", &[ANNA.0, BEN.0, MIA.0]);
    w.app.stand_ins().add_group("board", "Board", &[BEN.0]);
    for (who, address) in [(BEN, "ben@example.org"), (MIA, "mia@example.org")] {
        w.app.stand_ins().confirm_address(who.0, address);
    }
    w
}

#[test]
fn a_group_of_mine_is_offered_with_how_many_it_invites() {
    let mut w = with_team();

    let found = w.read("/guests?q=team");

    assert_eq!(
        (&found[0]["kind"], &found[0]["address"], &found[0]["count"]),
        (&json!("group"), &json!(TEAM), &json!(2))
    );
    assert!(w.read("/guests?q=board").as_array().unwrap().is_empty());
}

#[test]
fn the_people_of_a_group_are_named_one_by_one_without_myself() {
    let mut w = with_team();

    let people = w.read("/members?group=team");

    let ids: Vec<&str> = people
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [BEN.0, MIA.0]);
    assert!(people[0]["address"].as_str().unwrap().contains("ben"));
    assert!(w.refused(Method::Get, "/members?group=board", &json!({})));
}

fn meeting(w: &mut World) -> Value {
    let mut fields = with_guests(w, "Planning", &["ben@example.org", "mia@example.org"]);
    let people = fields["participants"].as_object_mut().unwrap();
    for one in people.values_mut().filter(|one| one["roles"][0] != "owner") {
        one["memberOf"] = json!(TEAM);
    }
    let mut group = person("Team", TEAM, "attendee");
    group["kind"] = json!("group");
    people.insert(TEAM.to_owned(), group);
    let calendar = w.own();
    w.create(&calendar, fields, json!([]))
}

#[test]
fn a_meeting_names_the_group_and_invites_each_of_its_people() {
    let mut w = with_team();

    let made = meeting(&mut w);

    let path = format!("{PERSONAL}{}.ics", made["uid"].as_str().unwrap());
    let file = w.dav("GET", &path, &[], "").text().replace("\r\n ", "");
    let group = file
        .lines()
        .find(|line| line.contains("CUTYPE=GROUP"))
        .unwrap();
    assert!(group.ends_with(&format!(":{TEAM}")), "{group}");
    assert!(group.contains("CN=Team"), "{group}");
    let of_team = format!("MEMBER=\"{TEAM}\"");
    assert_eq!(file.matches(&of_team).count(), 2, "{file}");
    assert!(w.sent().iter().all(|mail| mail.to != [TEAM]));
}

#[test]
fn writing_to_all_guests_does_not_miss_the_group() {
    let mut w = with_team();
    let made = meeting(&mut w);
    let input = json!({
        "calendarId": made["calendarId"], "uid": made["uid"],
        "start": 1_803_974_400, "text": "See you"
    });

    let missed = w.call(Method::Post, "/events/message", &input);

    assert_eq!(missed, json!([]));
}
