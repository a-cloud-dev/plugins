use crate::kit::{Office, go, refused, value};
use acloud::fetch::{Body, HeaderValue, Request};
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_slice, from_str, json};

const KEY: &str = "a-secret-of-the-media-server-that-is-long";
const PRESENT: &str = r#"{"participants":[
    {"identity":"2:aaaa1111","tracks":[]},
    {"identity":"ben:bbbb2222","tracks":[
        {"sid":"TR_talk","source":"MICROPHONE"},{"sid":"TR_look","source":"CAMERA"}]},
    {"identity":"cleo:cccc3333","tracks":[{"sid":"TR_quiet","source":"MICROPHONE","muted":true}]}]}"#;

fn with_sound(people: &[&str]) -> (Office, String) {
    let mut office = Office::start();
    let mut held = office.app.stand_ins();
    held.server("media", "meet.example.org", 443);
    held.answer("https://meet.example.org/", 200, "{}");
    held.answer(
        "https://meet.example.org/twirp/livekit.RoomService/ListParticipants",
        200,
        PRESENT,
    );
    drop(held);
    office.app.set_setting(
        "media_key_name",
        acloud::host::SettingValue::Text("chatkey".into()),
    );
    office
        .app
        .run(|| acloud::secrets::set("media_key", KEY))
        .expect("the key is kept");
    let room = office.room("bridge", people);
    office.be(people[0]);
    let call = format!("/call/{room}");
    does(&mut office, &format!("{call}/enter"), json!({}));
    (office, call)
}

fn does(office: &mut Office, path: &str, input: Value) {
    assert_eq!(office.post(path, input), Answer::Done, "{path}");
}

fn claims(token: &str) -> Value {
    let body = token.strip_prefix("stand-in.media_key.").expect("a pass");
    from_str(body).expect("claims are JSON")
}

fn commands(office: &mut Office) -> Vec<(String, Value)> {
    let sent: Vec<Request> = std::mem::take(&mut office.app.stand_ins().requests);
    sent.into_iter()
        .map(|request| {
            let Body::Bytes(body) = &request.body else {
                panic!("a command has a body")
            };
            let signed = request.headers.iter().any(
                |(_, value)| matches!(value, HeaderValue::Signed(name, _) if name == "media_key"),
            );
            assert!(signed, "{} is not signed", request.url);
            let name = request.url.rsplit('/').next().unwrap_or_default();
            (name.to_owned(), from_slice(body).expect("JSON"))
        })
        .collect()
}

fn names(commands: &[(String, Value)]) -> Vec<&str> {
    commands.iter().map(|(name, _)| name.as_str()).collect()
}

#[test]
fn who_is_in_the_call_gets_a_pass_for_this_call_only() {
    let (mut office, call) = with_sound(&["ada", "ben"]);
    let ask = format!("{call}/pass");
    let pass = value(office.post(&ask, json!({})))["pass"].clone();
    assert_eq!(pass["address"], "wss://meet.example.org/");
    let claims = claims(pass["token"].as_str().expect("a token"));
    assert_eq!(claims["iss"], "chatkey");
    assert_eq!(claims["sub"], pass["identity"]);
    assert_eq!(claims["video"]["room"], pass["place"]);
    assert_eq!(claims["video"]["roomJoin"], true);
    assert_eq!(claims["video"]["roomAdmin"], Value::Null);
    office.be("ben");
    assert_eq!(refused(&office.post(&ask, json!({}))), 403);
    office.be("cleo");
    assert_eq!(refused(&office.post(&ask, json!({}))), 404);
    office.be("ada");
    does(&mut office, &format!("{call}/leave"), json!({}));
    assert_eq!(refused(&office.post(&ask, json!({}))), 404);
}

#[test]
fn without_a_media_server_there_is_a_call_and_no_pass() {
    let mut office = Office::start();
    let call = format!("/call/{}", office.harbour);
    does(&mut office, &format!("{call}/enter"), json!({}));
    let answer = value(office.post(&format!("{call}/pass"), json!({})));
    assert_eq!(answer["pass"], Value::Null);
    assert_eq!(office.props(&call)["sound"], false);
    does(&mut office, &format!("{call}/end"), json!({}));
    office.app.run_jobs().expect("jobs run");
    assert!(office.app.stand_ins().requests.is_empty());
}

#[test]
fn only_who_leads_a_call_silences_others_or_ends_it() {
    let (mut office, call) = with_sound(&["ada", "ben", "cleo"]);
    office.be("ben");
    does(&mut office, &format!("{call}/enter"), json!({}));
    assert_eq!(office.props(&call)["leads"], false);
    for action in ["hush", "dismiss", "end"] {
        let answer = office.post(&format!("{call}/{action}"), json!({"person": "cleo"}));
        assert_eq!(refused(&answer), 403, "{action}");
    }
    office.be("ada");
    assert_eq!(office.props(&call)["leads"], true);
    does(
        &mut office,
        &format!("{call}/hush"),
        json!({"person": null}),
    );
    let sent = commands(&mut office);
    assert_eq!(names(&sent), ["ListParticipants", "MutePublishedTrack"]);
    assert_eq!(sent[1].1["track_sid"], "TR_talk");
    does(&mut office, &format!("{call}/end"), json!({}));
    assert_eq!(office.props(&call)["call"], Value::Null);
    office.app.run_jobs().expect("jobs run");
    assert_eq!(names(&commands(&mut office)), ["DeleteRoom"]);
}

#[test]
fn who_is_removed_from_the_room_is_out_of_its_call_too() {
    let (mut office, call) = with_sound(&["ada", "ben", "cleo"]);
    office.be("ben");
    does(&mut office, &format!("{call}/enter"), json!({}));
    office.be("ada");
    let room = call.replace("/call/", "/c/");
    does(
        &mut office,
        &format!("{room}/expel"),
        json!({"person": "ben"}),
    );
    office.app.run_jobs().expect("jobs run");
    let sent = commands(&mut office);
    assert_eq!(names(&sent), ["ListParticipants", "RemoveParticipant"]);
    assert_eq!(sent[1].1["identity"], "ben:bbbb2222");
    let seats = office.props(&call)["call"]["seats"].clone();
    let ben = seats
        .as_array()
        .and_then(|all| all.iter().find(|one| one["person"] == "ben").cloned());
    assert_eq!(ben.expect("a seat")["here"], false);
}

#[test]
fn a_person_is_in_one_call_at_a_time() {
    let (mut office, first) = with_sound(&["ada", "ben"]);
    let second = format!("/call/{}", office.harbour);
    does(&mut office, &format!("{second}/enter"), json!({}));
    assert_eq!(office.props(&first)["call"], Value::Null);
    let answer = value(office.post(&format!("{second}/stay"), json!({})));
    assert_eq!(answer["here"], true);
}

#[test]
fn a_call_between_two_is_over_when_the_other_declines() {
    let mut office = Office::start();
    let talk = go(office.post("/talk", json!({"people": ["ben"], "key": "t"})));
    let call = talk.replace("/c/", "/call/");
    does(&mut office, &format!("{call}/enter"), json!({}));
    office.be("ben");
    assert_eq!(office.props("/")["frame"]["ringing"]["name"], "ada");
    does(&mut office, &format!("{call}/decline"), json!({}));
    assert_eq!(office.props("/calls")["calls"][0]["way"], "declined");
    office.be("ada");
    assert_eq!(office.props(&call)["call"], Value::Null);
    let stay = value(office.post(&format!("{call}/stay"), json!({})));
    assert_eq!(stay["here"], false);
}
