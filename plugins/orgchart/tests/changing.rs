use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Kit, holder, reason, value};

#[test]
fn a_person_moves_with_their_team() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let left = kit.person("Jonas Barkholt", "Production", Some(top));
    let right = kit.person("Elif Yildirim", "Sales", Some(top));
    let low = kit.person("Omar Haddad", "Shift", Some(left));
    kit.changed(left, json!({"lead": right}));
    assert_eq!(
        kit.lead_of("Jonas Barkholt").as_deref(),
        Some("Elif Yildirim")
    );
    assert_eq!(kit.named("Omar Haddad").lead, Some(left));
    kit.changed(low, json!({"lead": 0}));
    assert_eq!(kit.named("Omar Haddad").lead, None);
}

#[test]
fn circles_are_impossible() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let left = kit.person("Jonas Barkholt", "Production", Some(top));
    let low = kit.person("Omar Haddad", "Shift", Some(left));
    for lead in [top, left, low] {
        let why = reason(kit.change(top, json!({"lead": lead})));
        assert_eq!(why, "Nobody can lead themselves, not even through others");
    }
    assert_eq!(kit.named("Mara Lindqvist").lead, None);
}

#[test]
fn several_people_share_a_position_and_leave_it_open() {
    let mut kit = Kit::start();
    let seat = kit.add(
        json!({"title": "Reception", "holders": [holder("Lea Winter"), holder("Nora Engel")]}),
    );
    assert_eq!(kit.named("Reception").name, "Lea Winter\nNora Engel");
    kit.changed(seat, json!({"holders": []}));
    let open = kit.named("Reception");
    assert_eq!((open.id, open.name.as_str()), (seat, ""));
    kit.changed(seat, json!({"holders": [holder("Emil Strand")]}));
    assert_eq!(kit.named("Emil Strand").id, seat);
    let nameless = kit.change(seat, json!({"holders": [], "title": ""}));
    assert_eq!(reason(nameless), "An open position needs a title");
}

#[test]
fn a_person_has_one_position_in_a_chart() {
    let mut kit = Kit::start();
    kit.account("2", "Mechanic", None);
    let mut again = holder("");
    again["person"] = json!("2");
    let path = kit.at("/seats");
    let input = json!({"patch": {"title": "Second", "holders": [again]}});
    let why = reason(kit.post(&path, input));
    assert_eq!(why, "Ben Cole already has a position in this chart");
    assert_eq!(kit.places().len(), 1);
}

#[test]
fn the_name_of_an_account_comes_from_the_cloud() {
    let mut kit = Kit::start();
    let mut one = holder("Somebody Else");
    one["person"] = json!("2");
    kit.add(json!({"title": "Mechanic", "holders": [one]}));
    assert_eq!(kit.places()[0].name, "Ben Cole");
    let mut nobody = holder("Ghost");
    nobody["person"] = json!("77");
    let path = kit.at("/seats");
    let input = json!({"patch": {"title": "Ghost", "holders": [nobody]}});
    assert!(matches!(kit.post(&path, input), Answer::Invalid(_)));
}

#[test]
fn a_chart_never_changes_what_another_chart_says_of_a_person() {
    let mut kit = Kit::start();
    let seat = kit.account("2", "Mechanic", None);
    kit.changed(seat, json!({"department": "Workshop"}));
    let first = kit.chart;
    let Answer::Redirect(path) = kit.post("/charts", json!({"name": "Second"})) else {
        panic!("a second chart")
    };
    kit.chart = path[3..].parse().expect("an id");
    let other = kit.account("2", "Head of Workshop", None);
    let step = kit.changed(other, json!({"title": "Chair", "department": "Board"}));
    assert_eq!(kit.undo(&step), Answer::Done);
    assert_eq!(kit.named("Ben Cole").title, "Head of Workshop");
    kit.chart = first;
    let here = kit.named("Ben Cole");
    assert_eq!(
        (here.title.as_str(), here.department.as_str()),
        ("Mechanic", "Workshop")
    );
}

#[test]
fn a_removed_position_leaves_its_team_with_the_next_lead() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let left = kit.person("Jonas Barkholt", "Production", Some(top));
    let low = kit.person("Omar Haddad", "Shift", Some(left));
    let path = kit.at(&format!("/seats/{left}"));
    let done = value(kit.delete(&path, json!({})));
    assert_eq!(kit.places().len(), 2);
    assert_eq!(kit.named("Omar Haddad").lead, Some(top));
    assert_eq!(kit.get(&path), Answer::NotFound);
    let step = done["step"].as_str().expect("a step");
    assert_eq!(kit.undo(step), Answer::Done);
    assert_eq!(kit.named("Omar Haddad").lead, Some(left));
    assert_eq!(kit.named("Jonas Barkholt").lead, Some(top));
    assert_eq!(kit.named("Omar Haddad").id, low);
}

#[test]
fn entries_have_limits_and_are_kept_as_plain_text() {
    let mut kit = Kit::start();
    let name = "<img src=x onerror=alert(1)>";
    kit.person(name, "  Many \n spaces ", None);
    let shown = kit.places();
    assert_eq!(
        (shown[0].name.as_str(), shown[0].title.as_str()),
        (name, "Many spaces")
    );
    let path = kit.at("/seats");
    let input = json!({"patch": {"title": "x".repeat(121)}});
    assert_eq!(
        reason(kit.post(&path, input)),
        "One of the entries is too long"
    );
    let crowd: Vec<_> = (0..21).map(|at| holder(&format!("P{at}"))).collect();
    let input = json!({"patch": {"title": "Crowd", "holders": crowd}});
    assert!(matches!(kit.post(&path, input), Answer::Invalid(_)));
}

#[test]
fn a_refusal_speaks_german() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    kit.app.set_language("de");
    let why = reason(kit.change(seat, json!({"lead": seat})));
    assert_eq!(
        why,
        "Niemand kann sich selbst leiten, auch nicht über andere"
    );
}

#[test]
fn a_position_has_a_small_list_of_roles() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    kit.changed(
        seat,
        json!({"roles": [" First  aid ", "May order", "first aid", ""]}),
    );
    assert_eq!(kit.card(seat)["roles"], json!(["First aid", "May order"]));
    let step = kit.changed(seat, json!({"title": "Chair"}));
    assert_eq!(kit.card(seat)["roles"], json!(["First aid", "May order"]));
    assert_eq!(kit.undo(&step), Answer::Done);
    let path = kit.at("/changes");
    let steps = kit.props(&path)["steps"]["steps"].clone();
    assert_eq!(
        steps[2]["lines"][0]["differences"],
        json!([{"field": "roles", "before": "", "after": "First aid, May order"}])
    );
    let many: Vec<String> = (0..11).map(|at| format!("Role {at}")).collect();
    assert!(reason(kit.change(seat, json!({"roles": many}))).contains("10 roles"));
    let long = "a".repeat(61);
    assert!(reason(kit.change(seat, json!({"roles": [long]}))).contains("too long"));
    kit.import(
        "roles.csv",
        b"name;roles\nMara Lindqvist;Fire safety, First aid\n",
    );
    assert_eq!(kit.card(seat)["roles"], json!(["Fire safety", "First aid"]));
}
