mod kit;

use acloud::pages::Answer;
use acloud::serde_json::json;
use kit::{Wiki, is_refused, titles};

#[test]
fn a_new_space_makes_its_creator_admin_and_gets_a_home_page() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({"starter": "team"}));
    let props = wiki.props("/spaces/TEAM/pages");
    assert_eq!(props["frame"]["space"]["role"], "admin");
    let front = ["Home", "Meeting notes", "Decisions", "Goals"];
    assert_eq!(titles(&props["frame"]["tree"]), front);
    assert_eq!(props["frame"]["tree"][0]["children"], true);
    let home = wiki.home("TEAM");
    assert_eq!(
        wiki.get("/spaces/TEAM"),
        Answer::Redirect(format!("/pages/{home}"))
    );
    let children = wiki.titles(&format!("/pages/{home}"), "children");
    assert_eq!(children, ["Meeting notes", "Decisions", "Goals"]);
}

#[test]
fn a_key_is_checked_and_used_once() {
    let mut wiki = Wiki::start();
    wiki.space("ops", json!({}));
    for key in ["ops", "", "_x", "a b", "ä"] {
        let answer = wiki.post("/spaces", json!({"key": key, "name": "Again"}));
        assert!(is_refused(&answer), "{key}");
    }
    let everyone_admin = json!({"key": "all", "name": "All", "default_role": "admin"});
    assert!(is_refused(&wiki.post("/spaces", everyone_admin)));
    assert!(is_refused(
        &wiki.post("/spaces", json!({"key": "x", "name": " "}))
    ));
}

#[test]
fn a_personal_space_exists_once_and_stays_private() {
    let mut wiki = Wiki::start();
    let first = wiki.post("/personal", json!({}));
    let second = wiki.post("/personal", json!({}));
    assert_eq!(first, Answer::Redirect("/spaces/~1".to_owned()));
    assert_eq!(first, second);
    let open = json!({"name": "Ada", "default_role": "view"});
    assert_eq!(wiki.put("/spaces/~1", open), Answer::Done);
    assert_eq!(wiki.ben().get("/spaces/~1"), Answer::NotFound);
}

#[test]
fn people_groups_and_everyone_get_the_role_they_were_given() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    assert_eq!(wiki.ben().get("/spaces/TEAM/pages"), Answer::NotFound);
    wiki.ada().grant("TEAM", "group", "20", "edit");
    let role = |wiki: &mut Wiki| wiki.props("/spaces/TEAM/pages")["frame"]["space"]["role"].clone();
    assert_eq!(role(wiki.ben()), "edit");
    assert_eq!(wiki.cleo().get("/spaces/TEAM/pages"), Answer::NotFound);
    let open = json!({"name": "Team", "default_role": "comment"});
    assert_eq!(wiki.ada().put("/spaces/TEAM", open), Answer::Done);
    assert_eq!(role(wiki.cleo()), "comment");
    assert_eq!(role(wiki.ben()), "edit");
    let new = json!({"space": space, "title": "x"});
    assert_eq!(wiki.cleo().post("/pages", new), Answer::Denied);
}

#[test]
fn a_revoked_right_ends_at_once() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "harbour");
    wiki.grant("TEAM", "user", "2", "edit");
    assert_eq!(wiki.ben().found("q=harbour"), ["Plan"]);
    wiki.ada().grant("TEAM", "user", "2", "none");
    assert!(wiki.ben().found("q=harbour").is_empty());
    assert_eq!(wiki.ben().get(&format!("/pages/{page}")), Answer::NotFound);
    assert_eq!(
        wiki.ben().get(&format!("/pages/{page}/edit")),
        Answer::NotFound
    );
}

#[test]
fn a_space_keeps_at_least_one_admin() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let leave = json!({"party": {"kind": "user", "id": "1"}, "role": "view"});
    assert!(is_refused(&wiki.put("/spaces/TEAM/grants", leave.clone())));
    wiki.grant("TEAM", "user", "2", "admin");
    assert_eq!(wiki.put("/spaces/TEAM/grants", leave), Answer::Done);
    let names = wiki.ben().props("/spaces/TEAM/settings")["grants"].clone();
    assert_eq!(names[0]["name"], "Ben Cole");
    assert_eq!(wiki.ada().get("/spaces/TEAM/settings"), Answer::Denied);
}

#[test]
fn only_admins_change_and_archive_and_everyone_with_access_can_star() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.page(space, None, "Plan", "harbour");
    wiki.grant("TEAM", "user", "2", "edit");
    let on = json!({"on": true});
    let ben = wiki.ben();
    assert_eq!(ben.put("/spaces/TEAM/archived", on.clone()), Answer::Denied);
    assert_eq!(
        ben.put("/spaces/TEAM", json!({"name": "x"})),
        Answer::Denied
    );
    assert_eq!(ben.put("/spaces/TEAM/marks/star", on.clone()), Answer::Done);
    assert_eq!(ben.props("/spaces")["found"][0]["starred"], true);
    let ada = wiki.ada();
    assert_eq!(ada.props("/spaces")["found"][0]["starred"], false);
    assert_eq!(ada.put("/spaces/TEAM/archived", on), Answer::Done);
    assert_eq!(ada.props("/spaces")["found"], json!([]));
    assert_eq!(
        ada.props("/spaces?archived=true")["found"][0]["key"],
        "TEAM"
    );
    assert!(ada.found("q=harbour").is_empty());
    assert!(is_refused(
        &ada.post("/pages", json!({"space": space, "title": "x"}))
    ));
    ada.put("/spaces/TEAM/archived", json!({"on": false}));
    assert_eq!(ada.found("q=harbour"), ["Plan"]);
}

#[test]
fn a_space_is_deleted_only_when_archived_and_named() {
    let mut wiki = Wiki::start();
    let space = wiki.space("old", json!({}));
    let page = wiki.page(space, None, "Plan", "harbour");
    let path = "/spaces/OLD";
    let key = |key: &str| json!({"key": key});
    let delete =
        |wiki: &mut Wiki, input| wiki.app.visit(acloud::http::Method::Delete, path, &input);
    assert!(is_refused(&delete(&mut wiki, key("OLD"))));
    wiki.put("/spaces/OLD/archived", json!({"on": true}));
    assert!(is_refused(&delete(&mut wiki, key("NEW"))));
    assert_eq!(
        delete(&mut wiki, key("OLD")),
        Answer::Redirect("/spaces".to_owned())
    );
    assert_eq!(wiki.get(&format!("/pages/{page}")), Answer::NotFound);
}
