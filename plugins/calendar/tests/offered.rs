use crate::common::*;
use acloud::serde_json::json;

const CARA: &str = "cara@outside.example";
const DAN: &str = "dan@outside.example";

#[test]
fn guests_are_offered_from_here_from_mail_and_as_written() {
    let mut w = World::new();

    let here = w.read("/guests?q=ben");
    assert_eq!(
        (&here[0]["kind"], &here[0]["id"]),
        (&json!("user"), &json!(BEN.0))
    );
    let written = w.read(&format!("/guests?q={DAN}"));
    assert_eq!(
        (&written[0]["kind"], &written[0]["address"]),
        (&json!("mail"), &json!(DAN))
    );
    assert!(w.read("/guests?q=dan@").as_array().unwrap().is_empty());
    assert_eq!(w.page("/")["me"]["mail"], "anna@example.org");
}

#[test]
fn guests_from_outside_are_offered_again_only_to_who_invited_them() {
    let mut w = World::new();
    let mut fields = with_guests(&mut w, "Planning", &[CARA]);
    fields["participants"][CARA]["name"] = json!("Cara Moss");
    let calendar = w.own();
    w.create(&calendar, fields.clone(), json!([]));
    fields["participants"][CARA]["name"] = json!(CARA);
    w.create(&calendar, fields, json!([]));
    let found = w.read("/guests?q=CAR");
    assert_eq!(
        (&found[0]["address"], &found[0]["name"]),
        (&json!(CARA), &json!("Cara Moss"))
    );
    assert!(w.sent().iter().all(|mail| mail.to == [CARA]));
    assert!(w.read("/guests?q=%25").as_array().unwrap().is_empty());
    w.act(BEN);
    assert!(w.read("/guests?q=car").as_array().unwrap().is_empty());
}
