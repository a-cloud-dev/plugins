use acloud::serde_json::{Value, json};
use orgchart::api::api;

use crate::kit::{COMPANY, Kit, holder};

impl Kit {
    #[track_caller]
    fn told(&mut self, tool: &str, input: Value) -> String {
        self.app.tool(tool, &input).expect("an answer").text
    }

    #[track_caller]
    fn standing(&mut self, person: &str) -> Vec<api::Standing> {
        let person = person.to_owned();
        let found = self.app.run(move || api::of(person.clone()));
        found.expect("an answer")
    }

    fn harbour() -> Self {
        let mut kit = Self::start();
        let top = kit.account("1", "Director", None);
        let deputy = kit.person("Mara Lindqvist", "Assistant", Some(top));
        let ben = kit.account("2", "Head of Store", Some(top));
        kit.changed(ben, json!({"deputy": deputy, "second": deputy, "department": "Store", "roles": ["First aid"]}));
        kit.add(json!({"title": "Driver", "department": "Store", "lead": ben, "holders": [holder("Omar Haddad")]}));
        kit.add(json!({"title": "Packer", "department": "Store", "lead": ben}));
        kit
    }
}

fn names(all: &[api::Colleague]) -> Vec<&str> {
    all.iter().map(|one| one.name.as_str()).collect()
}

#[test]
fn another_app_learns_where_a_person_stands() {
    let mut kit = Kit::harbour();
    let found = kit.standing("2");
    assert_eq!(found.len(), 1);
    let one = &found[0];
    assert_eq!(
        (one.title.as_str(), one.department.as_str()),
        ("Head of Store", "Store")
    );
    assert_eq!(names(&one.lead), ["Ada Berg"]);
    assert_eq!(one.lead[0].person.as_deref(), Some("1"));
    assert_eq!(names(&one.second_lead), ["Mara Lindqvist"]);
    assert_eq!(names(&one.deputy), ["Mara Lindqvist"]);
    assert_eq!((names(&one.team), one.team_size), (vec!["Omar Haddad"], 1));
    assert_eq!(one.roles, ["First aid"]);
    assert!(one.path.starts_with(&format!("/c/{}?at=", kit.chart)));
    assert!(kit.standing("3").is_empty());
}

#[test]
fn whoever_may_not_see_a_chart_learns_nothing_by_asking() {
    let mut kit = Kit::harbour();
    kit.let_in("everyone", None);
    kit.cleo();
    assert!(kit.standing("2").is_empty());
    let known = kit.told("who_leads", json!({"person": "Ben Cole"}));
    assert_eq!(
        known,
        kit.told("who_leads", json!({"person": "Nobody Such"}))
    );
    let store = kit.told("who_is_in", json!({"department": "Store"}));
    assert_eq!(
        store,
        kit.told("who_is_in", json!({"department": "No such"}))
    );
    let role = kit.told("who_has_role", json!({"role": "First aid"}));
    assert_eq!(role, store);
}

#[test]
fn a_hidden_deputy_is_not_told() {
    let mut kit = Kit::harbour();
    kit.settle(false, true, &["deputy"]);
    kit.cleo();
    assert!(kit.standing("2")[0].deputy.is_empty());
    let told = kit.told("who_leads", json!({"person": "ben"}));
    assert!(
        told.contains("led by Ada Berg") && !told.contains("deputy"),
        "{told}"
    );
    kit.ada();
    let told = kit.told("who_leads", json!({"person": "ben"}));
    assert!(told.contains("deputy Mara Lindqvist"), "{told}");
}

#[test]
fn an_assistant_names_departments_and_roles() {
    let mut kit = Kit::harbour();
    let store = kit.told("who_is_in", json!({"department": " store "}));
    assert!(
        store.contains("2 people") && store.contains("Omar Haddad (Driver)"),
        "{store}"
    );
    let aid = kit.told("who_has_role", json!({"role": "first aid"}));
    assert!(aid.contains("Ben Cole"), "{aid}");
    kit.import("company.csv", COMPANY);
    let many = kit.told("who_leads", json!({"person": "a"}));
    assert_eq!(many.lines().count(), 10);
    assert_eq!(
        kit.told("who_leads", json!({"person": " "})),
        "Give a name."
    );
}
