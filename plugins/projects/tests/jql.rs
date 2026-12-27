use crate::common::*;
use acloud::serde_json::{Value, json};

fn patch(w: &mut World, id: i64, body: Value) {
    let response = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(response);
}

fn made(w: &mut World, kind: &str, summary: &str, parent: Option<i64>) -> i64 {
    let kind = w.named("NET", "types", kind);
    let body = json!({"typeId": kind, "summary": summary, "parentId": parent});
    w.send("/NET/issues", body)["id"].as_i64().unwrap()
}

fn nets() -> (World, [i64; 4]) {
    let mut w = World::new();
    w.project("NET");
    w.project("ROD");
    let epic = made(&mut w, "Epic", "New nets", None);
    let task = made(&mut w, "Task", "Knot the net", Some(epic));
    let part = made(&mut w, "Subtask", "Buy twine", Some(task));
    let bug = made(&mut w, "Bug", "Net tears", None);
    w.issue("ROD", "Bend the rod");
    (w, [epic, task, part, bug])
}

fn all(w: &mut World, finds: &[(&str, &[&str])]) {
    for (query, expected) in finds {
        let ordered = format!("{query} ORDER BY key");
        assert_eq!(w.found(&ordered), *expected, "{query}");
    }
}

#[test]
fn issues_are_found_by_kind_family_and_links() {
    let (mut w, [_, task, _, bug]) = nets();
    let link = |to: &str, kind: &str| json!({"issue": to, "kind": kind});
    w.send(&format!("/issue/{task}/links"), link("NET-4", "blocks"));
    w.send(&format!("/issue/{bug}/links"), link("ROD-1", "relates"));
    all(
        &mut w,
        &[
            ("issuetype in subTaskIssueTypes()", &["NET-3"]),
            (
                "project = NET AND type in standardIssueTypes()",
                &["NET-1", "NET-2", "NET-4"],
            ),
            ("hierarchyLevel = 1", &["NET-1"]),
            ("hierarchyLevel < 0", &["NET-3"]),
            ("issue in childIssuesOf(NET-1)", &["NET-2", "NET-3"]),
            ("\"Epic Link\" = NET-1", &["NET-2"]),
            ("issueLinkType = blocks", &["NET-2"]),
            ("issueLinkType = \"is blocked by\"", &["NET-4"]),
            ("issueLinkType is EMPTY", &["NET-1", "NET-3"]),
            ("issue in linkedIssues(NET-4)", &["NET-2", "ROD-1"]),
            (
                "issue in linkedIssues(NET-4, \"is blocked by\")",
                &["NET-2"],
            ),
            ("issue in linkedIssues(NET-4, blocks)", &[]),
            ("key > NET-2", &["NET-3", "NET-4"]),
            ("key <= NET-2", &["NET-1", "NET-2"]),
            ("NOT key > NET-2", &["NET-1", "NET-2", "ROD-1"]),
        ],
    );
}

#[test]
fn issues_are_found_by_time_votes_and_views() {
    let (mut w, [epic, task, part, _]) = nets();
    patch(&mut w, epic, json!({"originalEstimate": 480}));
    patch(&mut w, task, json!({"originalEstimate": 60}));
    let work = json!({"minutes": 90, "workedOn": "2026-03-04", "note": "Tied knots"});
    w.send(&format!("/issue/{task}/worklogs"), work);
    w.put(&format!("/issue/{part}/vote"), json!({"voted": true}));
    w.send(
        &format!("/issue/{part}/comments"),
        json!({"body": doc("Done?")}),
    );
    all(
        &mut w,
        &[
            ("originalEstimate >= 1d", &["NET-1"]),
            ("originalEstimate < 1d", &["NET-2"]),
            ("originalEstimate = 1h", &["NET-2"]),
            (
                "originalEstimate is EMPTY AND project = NET",
                &["NET-3", "NET-4"],
            ),
            ("timeSpent > 1h", &["NET-2"]),
            ("timeSpent > \"1h 30m\"", &[]),
            ("workRatio > 100", &["NET-2"]),
            ("workRatio = 0", &["NET-1"]),
            ("worklogDate = 2026-03-04", &["NET-2"]),
            ("worklogDate > 2026-03-04", &[]),
            ("worklogDate < \"2026/03/05\"", &["NET-2"]),
            ("worklogAuthor = currentUser()", &["NET-2"]),
            ("worklogComment ~ knots", &["NET-2"]),
            ("votes > 0", &["NET-3"]),
            ("votes = 0 AND project = NET", &["NET-1", "NET-2", "NET-4"]),
            ("votes < 5 AND project = ROD", &["ROD-1"]),
            ("NOT votes = 0", &["NET-3"]),
            ("votes in (0, 1) AND project = ROD", &["ROD-1"]),
            ("comment is not EMPTY", &["NET-3"]),
            ("attachments is not EMPTY", &[]),
        ],
    );
}

#[test]
fn time_is_counted_in_the_units_of_jira() {
    let (mut w, _) = nets();
    let every = w.found("").len();
    for all in [
        "created > -30m",
        "created > -1M",
        "created > -1y",
        "created <= endOfMonth(\"+1M\")",
        "created >= startOfYear(\"-1y\")",
        "created > \"2026/01/01 10:00\"",
        "statusCategoryChangedDate > -1h",
        "resolutiondate is EMPTY",
    ] {
        assert_eq!(w.found(all).len(), every, "{all}");
    }
    assert!(w.found("created < -30m").is_empty());
    assert!(w.found("statusCategoryChangedDate < -1h").is_empty());
}

#[test]
fn versions_components_and_projects_are_named_by_functions() {
    let (mut w, [_, task, part, bug]) = nets();
    for (key, name) in [
        ("NET", "1.0"),
        ("NET", "2.0"),
        ("NET", "3.0"),
        ("ROD", "9.0"),
    ] {
        w.send(
            &format!("/{key}/config"),
            json!({"action": "addVersion", "name": name}),
        );
    }
    let [one, two, three] = ["1.0", "2.0", "3.0"].map(|name| w.named("NET", "versions", name));
    let day = |id: i64, on: &str| json!({"action": "releaseVersion", "id": id, "released": true, "releaseDate": on});
    w.send("/NET/config", day(one, "2026-02-01"));
    w.send("/NET/config", day(two, "2026-01-01"));
    patch(&mut w, task, json!({"versionIds": [one]}));
    patch(&mut w, part, json!({"versionIds": [two]}));
    patch(&mut w, bug, json!({"versionIds": [three]}));
    w.send(
        "/NET/config",
        json!({"action": "addComponent", "name": "Net"}),
    );
    let net = w.named("NET", "components", "Net");
    w.send(
        "/NET/config",
        json!({"action": "editComponent", "id": net, "name": "Net", "leadId": "anna"}),
    );
    patch(&mut w, bug, json!({"componentIds": [net]}));
    all(
        &mut w,
        &[
            ("fixVersion = latestReleasedVersion(NET)", &["NET-2"]),
            ("fixVersion in releasedVersions(NET)", &["NET-2", "NET-3"]),
            ("fixVersion in releasedVersions(ROD)", &[]),
            ("fixVersion in unreleasedVersions(NOWHERE)", &[]),
            ("fixVersion = earliestUnreleasedVersion()", &["NET-4"]),
            ("component in componentsLeadByUser()", &["NET-4"]),
            ("component in componentsLeadByUser(Ben)", &[]),
        ],
    );
    w.member("NET", BEN, "member");
    w.act(BEN);
    let administers = "project in projectsWhereUserHasRole(Administrators)";
    assert!(w.found(administers).is_empty());
    let member = "project in projectsWhereUserHasRole(Members)";
    assert_eq!(w.found(member).len(), 4);
    assert!(w.found("project in projectsLeadByUser()").is_empty());
    w.act(ANNA);
    assert_eq!(w.found(administers).len(), 5);
}

#[test]
fn a_saved_filter_stands_in_a_query_and_never_leads_to_itself() {
    let (mut w, [_, task, _, _]) = nets();
    patch(&mut w, task, json!({"priority": 5}));
    let urgent = w.send(
        "/filters",
        json!({"name": "Urgent work", "query": "priority = Highest"}),
    );
    all(
        &mut w,
        &[
            ("filter = \"Urgent work\"", &["NET-2"]),
            (
                "project = NET AND filter != \"urgent work\"",
                &["NET-1", "NET-3", "NET-4"],
            ),
        ],
    );
    let id = urgent["id"].as_i64().unwrap();
    let leading = |to: &str| json!({"name": "Urgent work", "query": format!("filter = \"{to}\"")});
    let address = format!("/filters/{id}");
    assert_eq!(w.app.put(&address, &leading("Urgent work")).status, 422);
    let next = json!({"name": "Next", "query": "filter = \"Urgent work\""});
    w.send("/filters", next);
    assert_eq!(w.app.put(&address, &leading("Next")).status, 422);
    assert_eq!(w.found("filter = Next"), ["NET-2"]);
    let asked = format!("/search?q={}", encoded("filter = \"Urgent work\""));
    w.act(BEN);
    assert_eq!(w.get(&asked).status, 422);
}

#[test]
fn what_a_person_touched_or_saw_is_found_only_within_what_is_visible() {
    let (mut w, [_, task, _, _]) = nets();
    w.member("NET", BEN, "member");
    w.act(BEN);
    patch(&mut w, task, json!({"summary": "Knot it"}));
    w.act(ANNA);
    all(
        &mut w,
        &[
            ("issue in updatedBy(Ben)", &["NET-2"]),
            ("issue in updatedBy(Ben, \"-1d\")", &["NET-2"]),
            (
                "issue in updatedBy(Ben, \"2020-01-01\", \"2020-02-01\")",
                &[],
            ),
        ],
    );
    w.act(BEN);
    assert_eq!(w.found("issue in updatedBy(Anna)").len(), 4);
    assert!(w.found("lastViewed is not EMPTY").is_empty());
    assert_eq!(w.found("votes = 0").len(), 4);
}

#[test]
fn a_refusal_speaks_the_language_of_the_person() {
    let (mut w, _) = nets();
    let mut said = |code: &str| {
        w.app.set_language(code);
        let refused = w.get("/search?q=foo%20%3D%20bar");
        refused.json().unwrap()["error"].clone()
    };
    assert_eq!(said("de"), "Unbekanntes Feld foo");
    assert_eq!(said("de-AT"), "Unbekanntes Feld foo");
    assert_eq!(said("en"), "Unknown field foo");
    assert_eq!(said(""), "Unknown field foo");
}

#[test]
fn an_environment_is_a_field_of_the_project_and_is_searched_by_its_name() {
    let (mut w, [_, task, _, bug]) = nets();
    let field =
        json!({"action": "addField", "name": "Environment", "kind": "paragraph", "options": []});
    let answer = w.app.post("/NET/config", &field);
    w.ok(answer);
    let field = w.named("NET", "fields", "Environment");
    patch(
        &mut w,
        bug,
        json!({"values": {field.to_string(): "Linux on the pier"}}),
    );
    patch(
        &mut w,
        task,
        json!({"values": {field.to_string(): "Harbour office"}}),
    );
    all(
        &mut w,
        &[
            ("environment ~ linux", &["NET-4"]),
            ("environment ~ \"harbour office\"", &["NET-2"]),
            (
                "project = NET AND environment is EMPTY",
                &["NET-1", "NET-3"],
            ),
            ("environment is not EMPTY", &["NET-2", "NET-4"]),
        ],
    );
}
