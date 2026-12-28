use acloud::serde_json::{Value, json};

use crate::kit::{Office, refused, value};

fn share(office: &mut Office, name: &str, size: usize) -> String {
    office
        .app
        .stand_ins()
        .attach(name, "application/pdf", &vec![b'a'; size]);
    let said = office.say("");
    said["event"].as_str().expect("an event").to_owned()
}

fn files(office: &mut Office, more: &str) -> Value {
    let path = format!("/c/{}?panel=files{more}", office.harbour);
    office.props(&path)["files"].clone()
}

fn names(files: &Value) -> Vec<String> {
    let all = files["messages"].as_array().into_iter().flatten();
    all.filter_map(|one| one["file"]["name"].as_str())
        .map(str::to_owned)
        .collect()
}

fn folder(office: &mut Office, name: &str) -> i64 {
    let made = value(office.act("folders", json!({ "name": name })));
    made.as_i64().expect("a folder")
}

#[test]
fn a_file_goes_into_a_folder_and_out_again() {
    let mut office = Office::start();
    let plan = share(&mut office, "plan.pdf", 3);
    share(&mut office, "tide.pdf", 9);
    let yard = folder(&mut office, "Yard");
    office.does("filed", json!({"events": [plan], "folder": yard}));
    let top = files(&mut office, "");
    assert_eq!(names(&top), ["tide.pdf"]);
    assert_eq!(
        top["folders"],
        json!([{"id": yard, "name": "Yard", "count": 1}])
    );
    let inside = files(&mut office, &format!("&folder={yard}"));
    assert_eq!(names(&inside), ["plan.pdf"]);
    office.be("ben");
    office.does("filed", json!({"events": [plan], "folder": null}));
    assert_eq!(names(&files(&mut office, "")), ["tide.pdf", "plan.pdf"]);
}

#[test]
fn a_folder_that_goes_leaves_its_files() {
    let mut office = Office::start();
    let plan = share(&mut office, "plan.pdf", 3);
    let yard = folder(&mut office, "Yard");
    office.does("filed", json!({"events": [plan], "folder": yard}));
    office.does(&format!("folders/{yard}"), json!({"name": "Harbour"}));
    assert_eq!(files(&mut office, "")["folders"][0]["name"], "Harbour");
    let there = office.there(&format!("folders/{yard}"));
    office.delete(&there);
    let left = files(&mut office, "");
    assert_eq!(
        (names(&left), &left["folders"]),
        (vec!["plan.pdf".to_owned()], &json!([]))
    );
}

#[test]
fn folders_have_names_of_their_own_and_belong_to_one_conversation() {
    let mut office = Office::start();
    let plan = share(&mut office, "plan.pdf", 3);
    let words = office.say("no file")["event"].clone();
    let yard = folder(&mut office, "Yard");
    assert_eq!(
        refused(&office.act("folders", json!({"name": "yard"}))),
        422
    );
    assert_eq!(refused(&office.act("folders", json!({"name": " "}))), 422);
    let pier = office.room("pier", &["ada"]);
    let foreign = json!({"events": [plan], "folder": yard});
    assert_eq!(
        refused(&office.post(&format!("/c/{pier}/filed"), foreign)),
        404
    );
    let wordy = json!({"events": [words], "folder": yard});
    assert_eq!(refused(&office.act("filed", wordy)), 404);
    office.be("cleo");
    assert_eq!(refused(&office.act("folders", json!({"name": "x"}))), 404);
}

#[test]
fn files_come_sorted_and_page_by_page() {
    let mut office = Office::start();
    for (name, size) in [("b.pdf", 9), ("c.pdf", 1), ("A.pdf", 5)] {
        share(&mut office, name, size);
    }
    let mut sorted = |asked: &str| names(&files(&mut office, asked));
    assert_eq!(sorted(""), ["A.pdf", "c.pdf", "b.pdf"]);
    assert_eq!(sorted("&sort=name"), ["A.pdf", "b.pdf", "c.pdf"]);
    assert_eq!(sorted("&sort=name&down=true"), ["c.pdf", "b.pdf", "A.pdf"]);
    assert_eq!(sorted("&sort=size&down=false"), ["c.pdf", "A.pdf", "b.pdf"]);
    assert_eq!(sorted("&sort=name&skip=2"), ["c.pdf"]);
    for at in 0..50 {
        share(&mut office, &format!("z{at}.pdf"), 1);
    }
    let first = files(&mut office, "&sort=name");
    assert_eq!((names(&first).len(), &first["total"]), (50, &json!(53)));
    let rest = files(&mut office, "&sort=name&skip=50");
    assert_eq!((names(&rest).len(), &rest["total"]), (3, &json!(53)));
    let beyond = files(&mut office, "&sort=name&skip=500");
    assert_eq!((names(&beyond).len(), &beyond["skip"]), (50, &json!(0)));
}
