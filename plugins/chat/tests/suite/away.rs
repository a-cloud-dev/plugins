use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::Office;

fn told(office: &mut Office) -> (Value, Value) {
    let props = office.props("/people");
    let frame = &props["frame"];
    (frame["sealing"].clone(), frame["sealed_away"].clone())
}

#[test]
fn without_the_keys_no_encrypted_chat_is_offered() {
    let mut office = Office::start();
    office.allow_sealed();
    assert_eq!(told(&mut office), (Value::Null, json!(false)));
    let wanted = json!({"people": ["ben"], "sealed": true, "key": "one"});
    match office.post("/talk", wanted) {
        Answer::Invalid(why) => assert!(format!("{why:?}").contains("problem.sealedAway")),
        other => panic!("an encrypted chat began: {other:?}"),
    }
}

#[test]
fn a_cloud_that_had_them_on_is_told_they_are_away() {
    let mut office = Office::start();
    office.allow_sealed();
    office
        .app
        .run(|| {
            acloud::db::statement(
                r#"INSERT INTO "cloud_name" ("only", "name", "since") VALUES (true, 'cloud.example.com', now())"#,
            )
            .execute()
        })
        .expect("the name is kept");
    assert_eq!(told(&mut office), (Value::Null, json!(true)));
}
