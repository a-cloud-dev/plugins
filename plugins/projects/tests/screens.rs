use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn open(w: &mut World, address: &str) -> (String, Value) {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => {
            let props = acloud::serde_json::from_str(&screen.props).unwrap();
            (screen.name, props)
        }
        other => panic!("{address} is not a page: {other:?}"),
    }
}

fn sent(w: &mut World, method: Method, address: &str, body: Value) {
    let answer = w.app.visit(method, address, &body);
    assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
}

fn asked(w: &mut World, method: Method, address: &str, body: Value) -> Value {
    match w.app.visit(method, address, &body) {
        Answer::Data(value) => acloud::serde_json::from_str(&value).unwrap(),
        other => panic!("{address} gives no data: {other:?}"),
    }
}

#[test]
fn the_start_page_is_the_own_work() {
    let mut w = World::new();
    w.project("WEB");
    let id = w.issue("WEB", "Assigned to me");
    let mine = json!({"patch": {"assigneeId": ANNA.0}, "back": "/"});
    sent(&mut w, Method::Patch, &format!("/issues/{id}"), mine);
    open(&mut w, "/WEB/issues/WEB-1");
    let (name, props) = open(&mut w, "/");
    assert_eq!(name, "YourWork");
    assert_eq!(keys(&props["work"]["assigned"]), ["WEB-1"]);
    assert_eq!(keys(&props["work"]["recent"]), ["WEB-1"]);
    assert!(!props["names"]["statuses"].as_array().unwrap().is_empty());
}

#[test]
fn the_issue_list_understands_words_and_queries_and_names_mistakes() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    w.issue("WEB", "Order by the harbour");
    w.issue("WEB", "Paint the wall");
    w.issue("OPS", "Harbour elsewhere");
    let mut listed = |q: &str| {
        let (name, props) = open(&mut w, &format!("/WEB/issues?q={}", encoded(q)));
        assert_eq!(name, "ProjectIssues");
        (
            keys(&props["found"]["page"]["issues"]),
            props["found"]["error"].clone(),
        )
    };
    assert_eq!(listed("harbour").0, ["WEB-1"]);
    assert_eq!(listed("").0.len(), 2);
    let named = listed("summary ~ \"order by\" ORDER BY key ASC");
    assert_eq!(named, (vec!["WEB-1".to_owned()], Value::Null));
    let (found, error) = listed("colour = red");
    assert!(found.is_empty());
    assert!(error.is_string());
    let (name, props) = open(&mut w, "/search?q=harbour");
    assert_eq!(name, "Search");
    assert_eq!(props["found"]["page"]["total"], 2);
}

#[test]
fn a_list_is_exported_as_a_file_and_changed_in_bulk() {
    let mut w = World::new();
    w.project("WEB");
    let ids = [w.issue("WEB", "One"), w.issue("WEB", "Two")];
    let answer = w.app.visit(Method::Get, "/WEB/issues?export=1", &json!({}));
    let Answer::Page(screen) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(screen.files[0].key, "issues.csv");
    let bulk = json!({"bulk": {"ids": ids, "addLabel": "ports"}});
    let result = asked(&mut w, Method::Post, "/bulk", bulk);
    assert_eq!(result, json!({"changed": 2, "failed": 0, "stayed": 0}));
    assert_eq!(w.found("labels = ports").len(), 2);
}

#[test]
fn planning_screens_open_for_viewers_and_settings_only_for_administrators() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "viewer");
    w.act(BEN);
    for (path, view) in [
        ("roadmap", "ProjectRoadmap"),
        ("releases", "ProjectReleases"),
        ("reports?days=60", "ProjectReports"),
    ] {
        assert_eq!(open(&mut w, &format!("/WEB/{path}")).0, view);
    }
    let answer = w.app.visit(Method::Get, "/WEB/settings", &json!({}));
    assert_eq!(answer, Answer::Denied);
    w.act(MIA);
    let answer = w.app.visit(Method::Get, "/WEB/issues", &json!({}));
    assert_eq!(answer, Answer::NotFound);
}

#[test]
fn settings_change_details_people_versions_and_rules() {
    let mut w = World::new();
    w.project("WEB");
    let back = "/WEB/settings";
    let name = json!({"project": {"name": "Website"}, "back": back});
    sent(&mut w, Method::Put, "/projects/WEB", name);
    let ben = json!({"member": {"userId": BEN.0, "role": "member"}, "back": back});
    sent(&mut w, Method::Put, "/WEB/members", ben);
    let version = json!({"change": {"action": "addVersion", "name": "1.0"}, "back": back});
    sent(&mut w, Method::Post, "/WEB/config", version);
    let rule = json!({"name": "Greet", "event": "created", "steps": [{"actions": [{"kind": "comment", "argument": "Hello"}]}]});
    let rule = json!({"rule": rule, "back": back});
    sent(&mut w, Method::Post, "/WEB/rules", rule);
    let (_, props) = open(&mut w, back);
    assert_eq!(props["project"]["name"], "Website");
    assert_eq!(props["config"]["versions"][0]["name"], "1.0");
    assert_eq!(props["rules"][0]["name"], "Greet");
    let names: Vec<&str> = props["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Anna", "Ben"]);
    w.act(BEN);
    let again = json!({"project": {"name": "Mine"}, "back": back});
    let answer = w.app.visit(Method::Put, "/projects/WEB", &again);
    assert_eq!(answer, Answer::Denied);
}

#[test]
fn filters_and_gadgets_belong_to_a_person() {
    let mut w = World::new();
    w.project("WEB");
    w.issue("WEB", "One");
    let filter = json!({"filter": {"name": "All", "query": "project = WEB"}});
    let made = asked(&mut w, Method::Post, "/filters", filter);
    let shares = format!("/shares/filter/{}", made["id"]);
    let shared = asked(&mut w, Method::Post, &shares, json!({"userId": BEN.0}));
    assert_eq!(shared[0]["name"], "Ben");
    let gadget = json!({"title": "Open", "kind": "count", "query": "", "groupBy": "status"});
    let change = json!({"action": "addGadget", "gadget": gadget});
    let change = json!({"change": change, "back": "/dashboard"});
    sent(&mut w, Method::Post, "/dashboard", change);
    let (name, props) = open(&mut w, "/dashboard");
    assert_eq!(name, "Dashboard");
    assert_eq!(props["gadgets"][0]["total"], 1);
    w.act(BEN);
    let (_, props) = open(&mut w, "/dashboard");
    assert_eq!(props["gadgets"], json!([]));
    assert_eq!(props["frame"]["filters"][0]["name"], "All");
}

#[test]
fn every_screen_of_a_project_hears_of_its_changes() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.issue("WEB", "Boat");
    let mut heard = |address: &str| match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => screen.watch.len(),
        other => panic!("{address}: {other:?}"),
    };
    let own = [
        "board",
        "backlog",
        "calendar",
        "issues",
        "issues/WEB-1",
        "releases",
        "reports",
        "roadmap",
        "settings",
        "summary",
    ];
    for part in own {
        assert_eq!(heard(&format!("/WEB/{part}")), 1, "{part}");
    }
    for over in [
        "/",
        "/dashboard",
        "/plan",
        "/plan/calendar",
        "/plan/program",
        "/plan/releases",
        "/plan/teams",
    ] {
        assert_eq!(heard(over), 2, "{over}");
    }
}

#[test]
fn an_issue_that_is_gone_leaves_the_page_around_it() {
    let mut w = World::new();
    w.project("WEB");
    w.issue("WEB", "Boat");
    for around in ["/WEB/board", "/WEB/backlog", "/WEB/calendar", "/", "/plan"] {
        let (_, props) = open(&mut w, &format!("{around}?issue=WEB-9"));
        assert!(props["panel"].is_null(), "{around}");
    }
    let (name, props) = open(&mut w, "/WEB/issues/WEB-9");
    assert_eq!(
        (name.as_str(), &props["issue"]),
        ("IssueGone", &json!("WEB-9"))
    );
    w.act(BEN);
    let answer = w.app.visit(Method::Get, "/WEB/issues/WEB-9", &json!({}));
    assert_eq!(answer, Answer::NotFound);
}
