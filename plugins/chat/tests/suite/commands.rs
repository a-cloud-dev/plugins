use crate::kit::{Office, refused, texts};
use acloud::serde_json::json;

#[test]
fn commands_do_what_they_say() {
    let mut office = Office::start();
    office.say("/me waves");
    office.say("/shrug no idea");
    let talk = office.talk();
    assert_eq!(texts(&talk["messages"]), ["waves", "no idea ¯\\_(ツ)_/¯"]);
    assert_eq!(talk["messages"][0]["kind"], "emote");
    office.say("/topic Berths and tides");
    assert_eq!(office.talk()["head"]["topic"], "Berths and tides");
    assert_eq!(office.say("/rename North Harbour")["note"], "note.renamed");
    assert_eq!(office.talk()["room"]["name"], "north-harbour");
    assert_eq!(office.say("/mute")["note"], "note.muted");
    assert_eq!(office.talk()["head"]["notify"], "nothing");
    assert_eq!(office.talk()["room"]["muted"], true);
    assert_eq!(office.say("/mute")["note"], "note.unmuted");
    assert_eq!(office.say("/away")["note"], "note.presence");
    assert_eq!(office.say("/saved")["go"], "/later");
}

#[test]
fn an_unknown_command_says_nothing_aloud() {
    let mut office = Office::start();
    let answer = office.act("say", json!({"text": "/nonsense", "key": "n"}));
    assert_eq!(refused(&answer), 422);
    assert_eq!(office.talk()["messages"], json!([]));
    office.say("/etc/hosts is a path");
    assert_eq!(texts(&office.talk()["messages"]), ["/etc/hosts is a path"]);
}

#[test]
fn people_are_invited_removed_and_written_to() {
    let mut office = Office::start();
    office.say("/invite @cleo");
    let shown = office.be("cleo").talk();
    assert_eq!(shown["room"]["invited"], false);
    assert_eq!(shown["head"]["can_send"], true);
    let answer = office.act("say", json!({"text": "/remove @ben", "key": "r"}));
    assert_eq!(refused(&answer), 403);
    office.be("ada").say("/remove @ben");
    let path = format!("/c/{}", office.harbour);
    assert_eq!(office.be("ben").status(&path), 404);

    let gone = office.be("ada").say("/dm @cleo Hello there");
    let path = gone["go"].as_str().expect("a path").to_owned();
    let shown = office.props(&path);
    assert_eq!(texts(&shown["messages"]), ["Hello there"]);
    assert_eq!(shown["room"]["kind"], "direct");
}

#[test]
fn an_exact_name_is_removed_and_namesakes_are_offered_to_choose() {
    let mut office = Office::start();
    for (id, name) in [
        ("bo", "Bo"),
        ("bo-2", "Bo Berg"),
        ("kim", "Kim"),
        ("kim-2", "Kim"),
    ] {
        office.app.stand_ins().add_person(id, name);
    }
    office.does("invite", json!({"people": ["bo", "bo-2", "kim", "kim-2"]}));
    assert_eq!(office.say("/remove @Bo")["note"], "note.removed");
    let room = office.harbour.clone();
    assert_eq!(office.be("bo").status(&format!("/c/{room}")), 404);
    let offered = office.be("ada").say("/remove Kim");
    let place = format!("/c/{room}?panel=members&find=Kim");
    assert_eq!(offered["go"], place);
    assert_eq!(office.props(&place)["find"], "Kim");
    let wanted = json!({"name": "ki"});
    let path = format!("/c/{room}/find-members");
    let found = crate::kit::value(office.post(&path, wanted.clone()));
    let ids: Vec<&str> = found
        .as_array()
        .expect("people")
        .iter()
        .filter_map(|one| one["person"].as_str())
        .collect();
    assert_eq!(ids, ["kim", "kim-2"]);
    assert_eq!(found[0]["role"], "member");
    assert_eq!(refused(&office.be("dario").post(&path, wanted)), 404);
}
