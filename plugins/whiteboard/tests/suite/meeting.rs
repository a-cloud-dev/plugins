use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::files::{opened, props, shown, started};

fn begin(app: &mut TestApp, file: &str, each: i64) -> Answer {
    let asked = json!({ "question": "What first?", "each": each, "things": ["a", "b", "c"] });
    app.visit(Method::Post, &format!("/edit/{file}/votings"), &asked)
}

fn voting(app: &mut TestApp, file: &str) -> Value {
    props(shown(app, file))["voting"].clone()
}

fn vote(app: &mut TestApp, id: &Value, thing: &str, count: i64) -> Answer {
    let given = json!({ "thing": thing, "count": count });
    app.visit(Method::Put, &format!("/votings/{id}/vote"), &given)
}

fn board(app: &mut TestApp) -> String {
    let file = opened(app, "Fair.excalidraw");
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.stand_ins().give_file("2", &file, false);
    file
}

fn is_hidden(answer: &Answer) -> bool {
    matches!(answer, Answer::NotFound | Answer::Denied)
}

#[test]
fn votes_are_hidden_until_the_end_even_from_who_started() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    begin(&mut app, &file, 3);
    let id = voting(&mut app, &file)["id"].clone();
    vote(&mut app, &id, "a", 1);
    app.sign_in("2", "Ben Example");
    vote(&mut app, &id, "a", 2);
    vote(&mut app, &id, "b", 1);

    let running = voting(&mut app, &file);
    app.sign_in("1", "Ada Example");
    let for_ada = voting(&mut app, &file);
    app.visit(Method::Post, &format!("/votings/{id}/end"), &json!({}));
    let ended = voting(&mut app, &file);

    let mine = json!([{ "thing": "a", "count": 2 }, { "thing": "b", "count": 1 }]);
    assert_eq!(running["mine"], mine);
    assert_eq!(for_ada["mine"], json!([{ "thing": "a", "count": 1 }]));
    for open in [running, for_ada] {
        assert_eq!((&open["results"], &open["people"]), (&json!([]), &json!(0)));
    }
    let results = json!([{ "thing": "a", "count": 3 }, { "thing": "b", "count": 1 }]);
    assert_eq!(ended["results"], results);
    assert_eq!(ended["people"], 2);
    Ok(())
}

#[test]
fn nobody_gives_more_votes_than_they_have() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    begin(&mut app, &file, 2);
    let id = voting(&mut app, &file)["id"].clone();
    vote(&mut app, &id, "a", 2);

    let refused = [
        vote(&mut app, &id, "b", 1),
        vote(&mut app, &id, "a", 3),
        vote(&mut app, &id, "a", -1),
        vote(&mut app, &id, "z", 0),
    ];
    vote(&mut app, &id, "a", 0);
    vote(&mut app, &id, "b", 2);

    assert!(refused.iter().all(|one| matches!(one, Answer::Invalid(_))));
    let mine = voting(&mut app, &file)["mine"].clone();
    assert_eq!(mine, json!([{ "thing": "b", "count": 2 }]));
    app.visit(Method::Post, &format!("/votings/{id}/end"), &json!({}));
    assert!(matches!(vote(&mut app, &id, "b", 1), Answer::Invalid(_)));
    Ok(())
}

#[test]
fn who_may_only_look_votes_but_neither_starts_nor_ends() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    begin(&mut app, &file, 2);
    let id = voting(&mut app, &file)["id"].clone();
    let clock = format!("/edit/{file}/clock");
    app.sign_in("2", "Ben Example");

    let refused = [
        begin(&mut app, &file, 1),
        app.visit(Method::Post, &format!("/votings/{id}/end"), &json!({})),
        app.visit(Method::Delete, &format!("/votings/{id}"), &json!({})),
        app.visit(Method::Put, &clock, &json!({ "left": 60, "runs": true })),
        app.visit(Method::Delete, &clock, &json!({})),
    ];

    assert!(refused.iter().all(is_hidden), "{refused:?}");
    assert!(!is_hidden(&vote(&mut app, &id, "a", 1)));
    app.sign_in("3", "Cem Example");
    assert!(is_hidden(&vote(&mut app, &id, "a", 1)));
    Ok(())
}

#[test]
fn a_new_voting_ends_the_one_before() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    begin(&mut app, &file, 2);
    let first = voting(&mut app, &file)["id"].clone();
    begin(&mut app, &file, 1);

    let now = voting(&mut app, &file);
    assert!(now["ended"].is_null() && now["id"] != first);
    assert!(matches!(vote(&mut app, &first, "a", 1), Answer::Invalid(_)));
    Ok(())
}

#[test]
fn a_result_stays_when_somebody_leaves_and_says_nothing_of_them() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    begin(&mut app, &file, 3);
    let id = voting(&mut app, &file)["id"].clone();
    vote(&mut app, &id, "a", 1);
    app.sign_in("2", "Ben Example");
    vote(&mut app, &id, "b", 2);
    app.sign_in("1", "Ada Example");
    app.visit(Method::Post, &format!("/votings/{id}/end"), &json!({}));
    let before = voting(&mut app, &file);

    let votes: Option<(i64,)> =
        app.run(|| acloud::db::statement(r#"SELECT count(*) FROM "vote""#).one())?;
    app.deliver(platform::PERSON_REMOVED, "2")?;

    assert_eq!(votes, Some((0,)));
    assert_eq!(before["people"], 2);
    assert_eq!(voting(&mut app, &file), before);
    Ok(())
}

#[test]
fn a_voting_about_very_many_things_is_refused() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    let mut asked = |count: i64| {
        let things: Vec<String> = (0..count).map(|at| format!("n{at}")).collect();
        let asked = json!({ "question": "", "each": 1, "things": things });
        app.visit(Method::Post, &format!("/edit/{file}/votings"), &asked)
    };

    assert!(matches!(asked(401), Answer::Invalid(_)));
    assert!(!matches!(asked(400), Answer::Invalid(_)));
    Ok(())
}

#[test]
fn the_clock_is_the_same_for_everybody_and_can_stand_still() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app);
    let clock = format!("/edit/{file}/clock");
    app.visit(Method::Put, &clock, &json!({ "left": 300, "runs": true }));
    app.sign_in("2", "Ben Example");
    let running = props(shown(&mut app, &file))["clock"].clone();
    app.sign_in("1", "Ada Example");
    app.visit(Method::Put, &clock, &json!({ "left": 120, "runs": false }));
    let still = props(shown(&mut app, &file))["clock"].clone();
    let odd = app.visit(Method::Put, &clock, &json!({ "left": 0, "runs": true }));
    app.visit(Method::Delete, &clock, &json!({}));

    let left = running["left"].as_i64().unwrap_or_default();
    assert!((1..=300).contains(&left) && running["runs"] == true);
    assert_eq!(still, json!({ "left": 120, "runs": false }));
    assert!(matches!(odd, Answer::Invalid(_)));
    assert!(props(shown(&mut app, &file))["clock"].is_null());
    Ok(())
}
