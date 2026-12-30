use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Kit, value};

#[test]
fn only_an_administrator_begins_a_chart() {
    let mut kit = Kit::empty();
    let answer = kit.ben().post("/charts", json!({"name": "Mine"}));
    assert_eq!(answer, Answer::Denied);
    assert_eq!(kit.props("/")["is_administrator"], false);
    assert_eq!(kit.ada().props("/")["is_administrator"], true);
}

#[test]
fn everybody_sees_a_new_chart_and_cannot_change_it() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    kit.ben();
    assert_eq!(kit.named("Mara Lindqvist").id, seat);
    assert!(matches!(
        kit.change(seat, json!({"title": "Boss"})),
        Answer::Invalid(_)
    ));
    let path = kit.at("/seats");
    let input = json!({"patch": {"title": "Boss"}});
    assert!(matches!(kit.post(&path, input), Answer::Invalid(_)));
    let path = kit.at(&format!("/seats/{seat}"));
    assert!(matches!(kit.delete(&path, json!({})), Answer::Invalid(_)));
    assert_eq!(kit.named("Mara Lindqvist").title, "Director");
}

#[test]
fn whoever_may_not_see_a_chart_learns_nothing_of_it() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    let step = kit.changed(seat, json!({"title": "Boss"}));
    let import = kit.bring("a.csv", b"name\nMara Lindqvist\n");
    kit.let_in("everyone", None);
    kit.ben();
    assert!(matches!(kit.get("/"), Answer::Page(_)));
    let secret = [
        "",
        "/changes",
        "/import",
        "/settings",
        "/people?q=ada",
        "/access?q=ada",
    ];
    for path in secret.map(|path| kit.at(path)) {
        assert_eq!(kit.get(&path), Answer::NotFound, "{path}");
    }
    assert_eq!(kit.get(&import), Answer::NotFound);
    assert_eq!(kit.post(&import, json!({})), Answer::NotFound);
    assert_eq!(kit.undo(&step), Answer::NotFound);
    assert_eq!(kit.change(seat, json!({"title": "Me"})), Answer::NotFound);
    let path = kit.at(&format!("/seats/{seat}"));
    assert_eq!(kit.get(&path), Answer::NotFound);
    assert_eq!(kit.delete(&path, json!({})), Answer::NotFound);
    let gone = kit.get("/c/999999");
    assert_eq!(gone, Answer::NotFound);
}

#[test]
fn a_position_of_another_chart_is_not_found() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    let Answer::Redirect(path) = kit.post("/charts", json!({"name": "Second"})) else {
        panic!("a second chart")
    };
    assert_eq!(kit.get(&format!("{path}/seats/{seat}")), Answer::NotFound);
    let input = json!({"patch": {"title": "Boss"}});
    let answer = kit.put(&format!("{path}/seats/{seat}"), input);
    assert_eq!(answer, Answer::NotFound);
    let input = json!({"patch": {"title": "New", "lead": seat}});
    assert!(matches!(
        kit.post(&format!("{path}/seats"), input),
        Answer::Invalid(_)
    ));
}

#[test]
fn named_people_edit_but_do_not_share() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    kit.let_in("user:2", Some("edit"));
    kit.ben().changed(seat, json!({"title": "Boss"}));
    assert_eq!(kit.named("Mara Lindqvist").title, "Boss");
    for path in ["/settings", "/access?q=a"].map(|path| kit.at(path)) {
        assert_eq!(kit.get(&path), Answer::Denied);
    }
    let path = kit.at("/access");
    let input = json!({"id": "user:3", "role": "manage"});
    assert_eq!(kit.put(&path, input), Answer::Denied);
}

#[test]
fn a_lead_changes_only_their_own_part() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let ben = kit.account("2", "Lead Mechanics", Some(top));
    let under = kit.person("Omar Haddad", "Engineer", Some(ben));
    let other = kit.person("Elif Yildirim", "Head of Sales", Some(top));
    let refused = |answer: Answer| assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    refused(kit.ben().change(under, json!({"title": "Senior"})));
    kit.ada().settle(true, true, &[]);
    kit.ben().changed(under, json!({"title": "Senior"}));
    refused(kit.change(other, json!({"title": "Lead"})));
    refused(kit.change(ben, json!({"title": "King"})));
    refused(kit.change(under, json!({"lead": other})));
    refused(kit.change(under, json!({"lead": 0})));
    refused(kit.change(other, json!({"lead": ben})));
    let made = kit.person("Till Horvat", "Trainee", Some(under));
    assert_eq!(kit.named("Till Horvat").lead, Some(under));
    kit.changed(made, json!({"lead": ben}));
    let path = kit.at("/changes");
    assert_eq!(kit.get(&path), Answer::NotFound);
}

#[test]
fn hidden_fields_reach_only_editors_and_the_person() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let one = json!({"person": null, "name": "Omar Haddad", "address": "omar@example.org", "phone": "4711", "place": "Lübeck", "since": "2020-02-01"});
    let seat = kit.add(json!({"title": "Engineer", "holders": [one], "deputy": top}));
    kit.settle(
        false,
        true,
        &["phone", "address", "place", "since", "deputy"],
    );
    let whole = kit.card(seat).to_string();
    assert!(whole.contains("4711") && whole.contains("omar@example.org"));
    kit.ben();
    let card = kit.card(seat);
    let shown = card.to_string();
    for secret in ["4711", "omar@example.org", "Lübeck", "2020-02-01"] {
        assert!(!shown.contains(secret), "{secret}");
    }
    assert!(card["deputy"].is_null());
    assert_eq!(kit.card(top)["stands_in"], json!([]));
    assert_eq!(kit.named("Omar Haddad").place, "");
    let entries = kit.app.search_entries(None, 100).expect("entries").entries;
    assert!(entries.iter().all(|entry| !entry.text.contains("Lübeck")));
}

#[test]
fn everyone_corrects_their_own_phone_and_place_if_allowed() {
    let mut kit = Kit::start();
    let ben = kit.account("2", "Mechanic", None);
    let path = kit.at("/me");
    let input = json!({"phone": "12 34", "place": "Kiel"});
    let done = kit.ben().put(&path, input.clone());
    assert_eq!(value(done)["seat"], ben);
    let card = kit.card(ben);
    assert_eq!(card["holders"][0]["phone"], "12 34");
    assert_eq!(card["title"], "Mechanic");
    assert_eq!(kit.cleo().put(&path, input.clone()), Answer::NotFound);
    kit.ada().settle(false, false, &[]);
    assert_eq!(kit.ben().put(&path, input), Answer::Denied);
    assert_eq!(kit.card(ben)["may_own"], false);
}

#[test]
fn an_import_belongs_to_who_brought_it() {
    let mut kit = Kit::start();
    kit.let_in("user:2", Some("edit"));
    let path = kit.bring("a.csv", b"name\nMara Lindqvist\n");
    assert_eq!(kit.ben().get(&path), Answer::NotFound);
    assert_eq!(kit.post(&path, json!({})), Answer::NotFound);
    let chart = kit.at("/import");
    assert_eq!(kit.cleo().post(&chart, json!({})), Answer::Denied);
}

#[test]
fn whoever_leads_nobody_changes_nothing_when_leads_may_edit() {
    let mut kit = Kit::start();
    let top = kit.account("1", "Director", None);
    let ben = kit.account("2", "Clerk", Some(top));
    kit.settle(true, true, &[]);
    let path = kit.at("");
    assert_eq!(kit.ben().props(&path)["frame"]["part"], "nothing");
    let add = kit.at("/seats");
    let input = json!({"patch": {"title": "Helper", "lead": ben}});
    assert!(matches!(kit.post(&add, input), Answer::Invalid(_)));
    kit.ada().person("Omar Haddad", "Driver", Some(ben));
    assert_eq!(kit.ben().props(&path)["frame"]["part"], "below");
}

#[test]
fn the_import_opens_only_for_those_who_may_edit() {
    let mut kit = Kit::start();
    let path = kit.at("/import");
    assert_eq!(kit.ben().get(&path), Answer::Denied);
}
