use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::prelude::Json;
use acloud::serde_json::json;

use latex::tables::Project;

use crate::kit::Desk;

#[path = "../../../kit/marked.rs"]
mod marked;

fn ada_goes(desk: &mut Desk, given_to: GivenTo) {
    desk.app.stand_ins().remove_person("1", given_to);
    desk.app.deliver(PERSON_REMOVED, "1").expect("it is heard");
    desk.app.run_jobs().expect("the jobs run");
}

fn to(person: &str) -> GivenTo {
    GivenTo::Person(person.to_owned())
}

#[test]
fn whom_the_administrator_chose_gets_the_projects_and_may_do_everything() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    desk.shared(project, "3", "edit");
    ada_goes(&mut desk, to("2"));

    let listed = desk.ben().props("/")["projects"][0].clone();
    assert_eq!(listed["is_mine"], true);
    assert_eq!(listed["owner"], "Ben Cole");
    let shown = desk.props(&format!("/projects/{project}"));
    assert_eq!(shown["role"], "owner");
    assert_eq!(shown["sharing"]["owner"]["title"], "Ben Cole");
    assert_eq!(shown["sharing"]["entries"][0]["title"], "Cleo Diaz");
}

#[test]
fn a_project_nobody_else_has_goes_with_the_person() {
    let mut desk = Desk::start();
    let alone = desk.project("article");
    let together = desk.project("blank");
    desk.shared(together, "2", "edit");
    ada_goes(&mut desk, GivenTo::Nobody);

    assert_eq!(desk.count("SELECT count(*) FROM project"), 1);
    assert_eq!(
        desk.count("SELECT count(DISTINCT project) FROM findable"),
        1
    );
    assert_eq!(desk.ben().paths(together), ["main.tex"]);
    assert!(!matches!(
        desk.get(&format!("/projects/{alone}")),
        Answer::Page(_)
    ));
}

#[test]
fn who_cannot_get_a_project_does_not_stop_the_others() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.shared(project, "2", "edit");
    desk.app.stand_ins().send_away("3");
    ada_goes(&mut desk, to("3"));

    assert_eq!(desk.ben().props("/")["projects"][0]["is_mine"], true);
}

#[test]
fn an_owner_chosen_later_is_the_owner_everywhere() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.shared(project, "2", "view");
    let old = move || {
        statement("UPDATE project SET owner = '9' WHERE id = $1")
            .bind(project)
            .execute()
    };
    desk.app.run(old).expect("the owner is somebody else");

    let shown = desk.ada().props(&format!("/projects/{project}?sharing=1"));
    assert_eq!(shown["sharing"]["owner"]["title"], "Ada Berg");
    assert_eq!(desk.props("/")["projects"][0]["is_mine"], true);
    let input = json!({"title": "Pier"});
    assert_eq!(
        desk.put(&format!("/projects/{project}"), input),
        Answer::Done
    );
    assert_eq!(desk.ben().props("/")["projects"][0]["owner"], "Ada Berg");
}

#[test]
fn own_marks_go_and_what_was_written_stays() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.shared(project, "2", "edit");
    let main = desk.entry(project, "main.tex");
    let remark = json!({"entry": main, "body": "Why, @Ada Berg?", "from": 0, "to": 4, "quote": "\\doc", "people": ["1"]});
    assert_eq!(
        desk.ben()
            .post(&format!("/projects/{project}/remarks"), remark),
        Answer::Done
    );
    let word = json!({"entry": main, "body": "So", "from": 0, "to": 4, "quote": "\\doc"});
    assert_eq!(
        desk.ada()
            .post(&format!("/projects/{project}/remarks"), word),
        Answer::Done
    );
    desk.put(&format!("/projects/{project}/starred"), json!({"on": true}));
    desk.ben()
        .put(&format!("/projects/{project}/starred"), json!({"on": true}));
    assert_eq!(desk.count("SELECT count(*) FROM mentioned"), 1);
    ada_goes(&mut desk, to("2"));

    assert_eq!(desk.count("SELECT count(*) FROM mentioned"), 0);
    assert_eq!(desk.count("SELECT count(*) FROM shelf"), 1);
    assert_eq!(
        desk.count("SELECT count(*) FROM shelf WHERE person = '2'"),
        1
    );
    assert!(desk.count("SELECT count(*) FROM findable") > 0);
    let shown = desk.ben().props(&format!("/projects/{project}"));
    let remarks = shown["remarks"].as_array().expect("remarks");
    assert!(remarks.iter().any(|one| one["body"] == "So"), "{remarks:?}");
}

#[test]
fn who_wrote_last_inherits_and_not_who_only_comments() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.shared(project, "2", "edit");
    desk.shared(project, "3", "edit");
    let main = desk.entry(project, "main.tex").to_string();
    desk.ben().typed(project, "2", json!({main.clone(): "Ben"}));
    desk.app.sign_in("3", "Cleo Diaz");
    desk.typed(project, "3", json!({main: "Cleo"}));
    let read = desk.ada().project("blank");
    desk.shared(read, "2", "comment");
    ada_goes(&mut desk, GivenTo::Nobody);

    let mine = |desk: &mut Desk| {
        let shown = desk.props("/")["projects"].clone();
        let all = shown.as_array().expect("projects").clone();
        let mine = all.iter().filter(|one| one["is_mine"] == true);
        mine.map(|one| one["id"].clone()).collect::<Vec<_>>()
    };
    desk.app.sign_in("3", "Cleo Diaz");
    assert_eq!(mine(&mut desk), [json!(project)]);
    assert!(mine(desk.ben()).is_empty());
    assert_eq!(desk.props(&format!("/projects/{project}"))["role"], "edit");
    assert_eq!(desk.props(&format!("/projects/{read}"))["role"], "comment");
}

#[test]
fn a_chosen_team_folder_deletes_nothing() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    ada_goes(&mut desk, GivenTo::TeamFolder("5".to_owned()));
    assert_eq!(desk.count("SELECT count(*) FROM project"), 1);
    let shown = desk.ben().get(&format!("/projects/{project}"));
    assert!(!matches!(shown, Answer::Page(_)));
}

#[test]
fn who_only_joined_is_not_the_one_who_wrote_last() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.shared(project, "2", "edit");
    desk.shared(project, "3", "edit");
    let main = desk.ben().entry(project, "main.tex").to_string();
    desk.typed(project, "2", json!({main.clone(): "By Ben"}));
    desk.waiting(project, "2", json!({"files": {main: "More by Ben"}}));
    let save = format!("/projects/{project}/save");
    desk.app.sign_in("3", "Cleo Diaz");
    desk.post(&save, json!({"wrote": false}));
    let listed = desk.props("/")["projects"][0].clone();
    assert_eq!(listed["changed_by"], "Ben Cole");
    desk.post(
        &format!("/projects/{project}/versions"),
        json!({"label": ""}),
    );
    let past = desk.data(&format!("/projects/{project}/versions"));
    assert_eq!(past["versions"][0]["people"], json!(["Ben Cole"]));
}

fn many(desk: &mut Desk, most: i64) {
    let first = desk.project("blank");
    let made: Vec<(i64,)> = desk
        .app
        .run(|| {
            statement(
                "INSERT INTO project (title, main, program, language, owner, created_at, changed_at,
                                      changed_by, saved, writers)
                 SELECT title, main, program, language, owner, created_at, changed_at,
                        changed_by, saved, writers
                 FROM project, jsonb_array_elements_text($2::jsonb) WHERE id = $1 RETURNING id",
            )
            .bind(first)
            .bind(Json((2..=most).collect::<Vec<i64>>()))
            .rows()
        })
        .expect("projects are made");
    let registered = desk.app.run(|| {
        made.iter()
            .try_for_each(|(project,)| Project::item(project).register())
    });
    registered.expect("they are registered");
}

fn ada_goes_in_steps(desk: &mut Desk, given_to: GivenTo) -> usize {
    desk.app.stand_ins().remove_person("1", given_to);
    let mut tries = 1;
    while let Err(why) = desk.app.deliver(PERSON_REMOVED, "1") {
        assert!(tries < 10, "it never ends: {why}");
        tries += 1;
    }
    tries
}

#[test]
fn more_projects_than_one_transaction_holds_all_go() {
    let mut desk = Desk::start();
    many(&mut desk, 2_300);
    let tries = ada_goes_in_steps(&mut desk, GivenTo::Nobody);
    assert!(tries > 1, "one delivery was enough");
    assert_eq!(desk.count("SELECT count(*) FROM project"), 0);
}

#[test]
fn more_projects_than_one_transaction_holds_all_change_hands() {
    let mut desk = Desk::start();
    many(&mut desk, 1_100);
    ada_goes_in_steps(&mut desk, to("2"));
    let hers = "SELECT count(*) FROM project WHERE owner = '2'";
    assert_eq!(desk.count(hers), 1_100);
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut desk = Desk::start();
    marked::all_marked_rows_go(
        &mut desk.app,
        ["2", "3"],
        &marked::Apart::default(),
        |app| {
            app.stand_ins().remove_person("2", GivenTo::Nobody);
            app.deliver(PERSON_REMOVED, "2").expect("it is heard");
            app.run_jobs().expect("the jobs run");
        },
    )
    .expect("every table is asked");
}

fn left_to_an_administrator(desk: &mut Desk) -> i64 {
    let project = desk.project("article");
    ada_goes(desk, GivenTo::TeamFolder("5".to_owned()));
    let left = desk.app.stand_ins().left();
    let left: Vec<&str> = left.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(left, [project.to_string()]);
    project
}

#[test]
fn a_left_project_belongs_to_whom_an_administrator_names() {
    let mut desk = Desk::start();
    let project = left_to_an_administrator(&mut desk);
    let id = project.to_string();
    let given = desk.app.hand_over_left("project", &id, "2");
    given.expect("it is given");
    desk.app.run_jobs().expect("the jobs run");

    let hers = "SELECT count(*) FROM project WHERE owner = '2'";
    assert_eq!(desk.count(hers), 1);
    assert!(desk.count("SELECT count(*) FROM findable") > 0);
    let shown = desk.ben().props(&format!("/projects/{project}"));
    assert_eq!(shown["sharing"]["owner"]["title"], "Ben Cole");
}

#[test]
fn a_left_project_goes_when_an_administrator_deletes_it() {
    let mut desk = Desk::start();
    let id = left_to_an_administrator(&mut desk).to_string();
    let gone = desk.app.delete_left("project", &id);
    gone.expect("it is deleted");
    desk.app.run_jobs().expect("the jobs run");

    assert_eq!(desk.count("SELECT count(*) FROM project"), 0);
    assert_eq!(desk.count("SELECT count(*) FROM findable"), 0);
}
