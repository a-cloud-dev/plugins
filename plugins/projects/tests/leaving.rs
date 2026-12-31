use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::serde_json::{Value, json};
use acloud::sharing::Resource;

use crate::common::*;

#[path = "../../../kit/marked.rs"]
mod marked;

const KINDS: [&str; 3] = ["saved_filter", "dashboard", "saved_plan"];
const OWNED: &str = r#"SELECT (SELECT count(*) FROM "saved_filter" WHERE "owner_id" = $1),
    (SELECT count(*) FROM "dashboard" WHERE "owner_id" = $1),
    (SELECT count(*) FROM "saved_plan" WHERE "owner_id" = $1),
    (SELECT count(*) FROM "gadget" WHERE "user_id" = $1)"#;

type Counts = (i64, i64, i64, i64);

impl World {
    fn owned(&mut self, person: &'static str) -> Counts {
        let found = self
            .app
            .run(|| statement(OWNED).bind(person.to_owned()).one::<Counts>());
        found.unwrap().unwrap()
    }

    fn goes(&mut self, given_to: GivenTo) {
        self.app.stand_ins().remove_person(ANNA.0, given_to);
        self.app.deliver(PERSON_REMOVED, ANNA.0).unwrap();
    }
}

fn things(is_shared: bool) -> World {
    let mut w = World::new();
    w.project("WEB");
    w.send(
        "/filters",
        json!({"name": "Urgent", "query": "priority = High"}),
    );
    let tile = json!({"title": "All", "kind": "list", "query": ""});
    w.send(
        "/dashboards",
        json!({"action": "addGadget", "gadget": tile}),
    );
    let plan = json!({"back": "/plan", "plan": {"name": "Season", "projects": "WEB"}});
    w.app
        .visit(acloud::http::Method::Post, "/plan/saved", &plan);
    assert_eq!(w.owned(ANNA.0), (1, 1, 1, 1));
    if is_shared {
        for kind in ["filter", "dashboard", "plan"] {
            let to = json!({"userId": BEN.0});
            w.app.visit(
                acloud::http::Method::Post,
                &format!("/shares/{kind}/1"),
                &to,
            );
        }
    }
    w
}

#[test]
fn shared_things_of_a_gone_person_go_to_the_heir_with_their_rows() {
    let mut w = things(true);
    w.goes(GivenTo::Person(MIA.0.to_owned()));
    assert_eq!(w.owned(MIA.0), (1, 1, 1, 1));
    assert_eq!(w.owned(ANNA.0), (0, 0, 0, 0));
    w.app.deliver(PERSON_REMOVED, ANNA.0).unwrap();
    assert_eq!(w.owned(MIA.0), (1, 1, 1, 1));
    w.act(MIA);
    assert_eq!(w.read("/filters")[0]["mine"], Value::Bool(true));
    w.act(BEN);
    assert_eq!(w.read("/filters")[0]["ownerName"], "Mia");
}

#[test]
fn shared_things_stay_with_those_who_have_them_when_nobody_is_chosen() {
    let mut w = things(true);
    w.goes(GivenTo::Nobody);
    assert_eq!(w.owned(ANNA.0), (1, 1, 1, 1));
    w.act(BEN);
    assert_eq!(w.read("/filters")[0]["name"], "Urgent");
    assert_eq!(w.read("/dashboard?id=1").as_array().map(Vec::len), Some(1));
}

#[test]
fn a_refused_heir_owns_nothing() {
    let mut w = things(true);
    w.app.stand_ins().send_away(MIA.0);
    w.goes(GivenTo::Person(MIA.0.to_owned()));
    assert_eq!(w.owned(MIA.0), (0, 0, 0, 0));
    assert_eq!(w.owned(ANNA.0), (1, 1, 1, 1));
}

#[test]
fn what_nobody_else_has_goes_with_its_rows() {
    let mut w = things(false);
    w.goes(GivenTo::Person(MIA.0.to_owned()));
    assert_eq!(w.owned(ANNA.0), (0, 0, 0, 0));
    assert_eq!(w.owned(MIA.0), (0, 0, 0, 0));
    for kind in KINDS {
        let again = w
            .app
            .run(|| Resource::new("projects", kind, "1").register());
        assert!(again.is_ok(), "{kind} is still registered");
    }
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut w = World::new();
    let people = [ANNA.0, BEN.0];
    let apart = marked::Apart {
        parents: &[
            ("issue_type.project_id", "project"),
            ("status.project_id", "project"),
            ("project_star.project_id", "project"),
            ("issue.project_id", "project"),
            ("issue.type_id", "issue_type"),
            ("issue.status_id", "status"),
            ("comment.issue_id", "issue"),
            ("issue_view.issue_id", "issue"),
            ("reminder.issue_id", "issue"),
            ("watcher.issue_id", "issue"),
        ],
        values: &[
            ("project.kind", "scrum"),
            ("issue.priority", "3"),
            ("gadget.kind", "list"),
            ("status.category", "todo"),
            ("issue_type.level", "1"),
        ],
        ..Default::default()
    };
    marked::all_marked_rows_go(&mut w.app, people, &apart, |app| {
        app.stand_ins().remove_person(ANNA.0, GivenTo::Nobody);
        app.deliver(PERSON_REMOVED, ANNA.0).expect("it is heard");
    })
    .expect("every table is asked");
}
