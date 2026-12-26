use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Office, go, refused, room_named, texts, value};

fn team(office: &mut Office) -> (String, String) {
    let wanted = json!({"name": "Harbour", "about": "", "general": "General", "people": [{"id": "ben", "name": "ben"}], "key": "team"});
    let path = go(office.post("/teams", wanted));
    let id = office.props("/teams")["frame"]["teams"][0]["id"].to_string();
    (path, id)
}

#[test]
fn an_archived_team_is_read_by_all_written_by_nobody_and_comes_back() {
    let mut office = Office::start();
    let (path, id) = team(&mut office);
    let say = format!("{path}/say");
    let words = json!({"text": "Low at six", "key": "a"});
    let event = value(office.post(&say, words))["event"].clone();
    let archive = format!("/teams/{id}/archive");
    let shut = json!({"shut": true});
    assert_eq!(refused(&office.be("ben").post(&archive, shut.clone())), 403);
    assert_eq!(office.be("ada").post(&archive, shut.clone()), Answer::Done);
    assert_eq!(office.post(&archive, shut), Answer::Done);
    let number: i64 = id.parse().expect("a number");
    let wanted = json!({"name": "in", "topic": "", "people": [], "listed": true, "team": number, "key": "c"});
    let refusals = [
        ("/channels".to_owned(), wanted),
        (say.clone(), json!({"text": "Late", "key": "b"})),
        (
            say.clone(),
            json!({"text": "Late", "key": "d", "thread": event}),
        ),
        (
            format!("{path}/edit"),
            json!({"event": event, "text": "Low at seven", "key": "e"}),
        ),
        (
            format!("{path}/react"),
            json!({"event": event, "reaction": "👍", "key": "f"}),
        ),
    ];
    for (way, input) in &refusals {
        assert_eq!(refused(&office.post(way, input.clone())), 422, "{way}");
    }
    let settings = json!({"topic": "New"});
    assert_eq!(
        refused(&office.post(&format!("{path}/settings"), settings)),
        403
    );
    let shown = office.be("ben").props(&path);
    assert!(texts(&shown["messages"]).contains(&"Low at six"));
    assert_eq!(shown["head"]["can_send"], false);
    assert_eq!(shown["frame"]["teams"][0]["shut"], true);
    let back = json!({"shut": false});
    assert_eq!(office.be("ada").post(&archive, back), Answer::Done);
    let again = json!({"text": "Here again", "key": "g"});
    assert!(matches!(
        office.be("ben").post(&say, again),
        Answer::Data(_)
    ));
}

#[test]
fn an_archived_team_that_is_dissolved_leaves_channels_that_can_be_used() {
    let mut office = Office::start();
    let (path, id) = team(&mut office);
    office.post(&format!("/teams/{id}/archive"), json!({"shut": true}));
    let gone = office
        .app
        .visit(Method::Delete, &format!("/teams/{id}"), &Value::Null);
    assert_eq!(gone, Answer::Done);
    let props = office.props("/teams");
    assert_eq!(room_named(&props, "general")["team"], Value::Null);
    let words = json!({"text": "Still here", "key": "a"});
    assert!(matches!(
        office.post(&format!("{path}/say"), words),
        Answer::Data(_)
    ));
}
