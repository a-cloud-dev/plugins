use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};

use crate::kit::{COMPANY, Kit, holder};

impl Kit {
    fn keep(&mut self, input: Value, content: Option<&[u8]>) -> Answer {
        if let Some(content) = content {
            let mut held = self.app.stand_ins();
            held.attach("sent.bin", "application/octet-stream", content);
        }
        let path = self.at("/export/files");
        self.post(&path, input)
    }

    fn folder(&mut self, person: &str, writable: bool) -> String {
        let mut held = self.app.stand_ins();
        let folder = held.add_folder(None, "papers");
        held.give_file(person, &folder, writable);
        folder
    }

    #[track_caller]
    fn kept(&mut self) -> Value {
        let path = self.at("/export");
        self.props(&path)["kept"].clone()
    }

    #[track_caller]
    pub fn list(&mut self) -> String {
        let path = self.at("/export");
        let Answer::Page(screen) = self.post(&path, json!({"kind": "csv"})) else {
            panic!("the page with the file")
        };
        let file = screen.files.iter().find(|file| file.key == "made");
        let FileSource::Blob(blob) = file.expect("a list").source.clone() else {
            panic!("a file of the app")
        };
        let bytes = self.app.run(|| acloud::blobs::get(&blob)?.bytes());
        String::from_utf8(bytes.expect("the content")).expect("text")
    }
}

#[test]
fn an_exported_list_changes_nothing_when_it_is_read_again() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let seat = kit.named("Mara Lindqvist").id;
    let step = kit.changed(seat, json!({"roles": ["First aid", "May order"]}));
    assert!(!step.is_empty());
    let list = kit.list();
    assert!(list.starts_with('\u{feff}'), "Excel needs the mark");
    let path = kit.bring("again.csv", list.as_bytes());
    let preview = kit.preview(&path);
    assert_eq!(preview["same_count"], 60, "{preview}");
    assert_eq!(preview["added_count"], 0);
    assert_eq!(preview["changed_count"], 0);
    assert_eq!(preview["problem_count"], 0);
}

#[test]
fn an_exported_list_builds_the_same_chart_elsewhere() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let twin = kit.person("Omar Haddad", "Driver", None);
    let below = kit.person("Ida Lund", "Helper", Some(twin));
    let (list, before) = (kit.list(), kit.places());
    let leads = |all: &[crate::kit::Place]| -> Vec<(String, String, Option<String>)> {
        let title = |id: i64| {
            all.iter()
                .find(|one| one.id == id)
                .map(|one| one.title.clone())
        };
        let line = |one: &crate::kit::Place| {
            (
                one.name.clone(),
                one.title.clone(),
                one.lead.and_then(title),
            )
        };
        let mut found: Vec<_> = all.iter().map(line).collect();
        found.sort();
        found
    };
    assert!(below > 0);
    let mut other = Kit::start();
    other.import("company.csv", list.as_bytes());
    let after = leads(&other.places());
    let gone: Vec<_> = leads(&before)
        .into_iter()
        .filter(|one| !after.contains(one))
        .collect();
    assert_eq!((gone, after.len()), (vec![], before.len()));
}

#[test]
fn a_list_holds_only_what_its_reader_may_see() {
    let mut kit = Kit::start();
    let mut one = holder("Mara Lindqvist");
    one["phone"] = json!("+49 40 5550 100");
    one["address"] = json!("mara@example.org");
    kit.add(json!({"title": "Director", "holders": [one]}));
    kit.settle(false, true, &["phone", "address"]);
    assert!(kit.list().contains("5550 100"));
    let seen = kit.ben().list();
    assert!(seen.contains("Mara Lindqvist"), "{seen}");
    assert!(!seen.contains("5550") && !seen.contains("mara@"), "{seen}");
    kit.ada().let_in("group:10", None);
    let path = kit.at("/export");
    let answer = kit.ben().post(&path, json!({"kind": "csv"}));
    assert_eq!(answer, Answer::NotFound);
}

#[test]
fn a_cell_is_never_a_formula_and_comes_back_as_it_was() {
    let mut kit = Kit::start();
    let title = "=HYPERLINK(\"https://example.org\")";
    let mut one = holder("Mara Lindqvist");
    one["phone"] = json!("+49 40 5550 100");
    kit.add(json!({"title": title, "holders": [one]}));
    let list = kit.list();
    assert!(!list.contains(";=") && !list.contains("\"="), "{list}");
    assert!(list.contains("+49 40 5550 100"), "{list}");
    let path = kit.bring("again.csv", list.as_bytes());
    assert_eq!(kit.preview(&path)["same_count"], 1);
}

#[test]
fn twins_and_people_who_share_a_position_come_back_where_they_were() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    for _ in 0..2 {
        kit.add(json!({"title": "Driver", "department": "Store", "lead": top}));
        kit.person("Omar Haddad", "Packer", Some(top));
    }
    let shared = json!([holder("Ida Lund"), holder("Per Holm")]);
    kit.add(json!({"title": "Reception", "lead": top, "holders": shared}));
    let list = kit.list();
    let path = kit.bring("again.csv", list.as_bytes());
    let preview = kit.preview(&path);
    assert_eq!(preview["problem_count"], 0, "{preview}");
    assert_eq!(
        (&preview["added_count"], &preview["changed_count"]),
        (&json!(0), &json!(0))
    );
    let mut other = Kit::start();
    other.import("company.csv", list.as_bytes());
    assert_eq!(other.places().len(), 6);
    assert_eq!(other.named("Ida Lund\nPer Holm").title, "Reception");
}

#[test]
fn a_file_is_kept_in_files_and_renewed_at_the_same_place() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    let folder = kit.folder("1", true);
    let first = json!({"kind": "csv"});
    let nowhere = kit.keep(first.clone(), None);
    assert!(matches!(&nowhere, Answer::Invalid(why) if why[0].0 == "folder"));
    let input = json!({"kind": "csv", "folder": folder});
    assert_eq!(kit.keep(input, None), Answer::Done);
    let kept = kit.kept();
    assert_eq!(kept[0]["name"], "Harbour works.csv");
    kit.person("Omar Haddad", "Driver", None);
    assert_eq!(kit.keep(first.clone(), None), Answer::Done);
    assert_eq!(kit.kept(), kept);
    let file = kept[0]["file"].as_str().expect("a file").to_owned();
    let versions = kit.app.stand_ins().file_versions(&file);
    let newest = versions
        .iter()
        .filter(|text| String::from_utf8_lossy(text).contains("Omar"));
    assert_eq!((versions.len(), newest.count()), (2, 1));
    let picture = kit.keep(json!({"kind": "png"}), Some(b"\x89PNG made up"));
    assert_eq!(picture, Answer::Done);
    assert_eq!(kit.kept()[1]["name"], "Harbour works.png");
    kit.app.stand_ins().take_back_file("1", &folder);
    assert!(matches!(kit.keep(first, None), Answer::Invalid(_)));
}

#[test]
fn a_drawing_goes_beside_a_file_of_the_same_name_and_is_what_it_says() {
    let mut kit = Kit::start();
    let folder = kit.folder("1", true);
    kit.app
        .stand_ins()
        .add_file(Some(&folder), "Harbour works.pdf", b"of somebody else");
    let input = json!({"kind": "pdf", "folder": folder});
    let wrong = kit.keep(input.clone(), Some(b"<html>"));
    assert!(matches!(wrong, Answer::Invalid(_)), "{wrong:?}");
    assert_eq!(kit.keep(input, Some(b"%PDF-1.7 made up")), Answer::Done);
    assert_eq!(kit.kept()[0]["name"], "Harbour works 2.pdf");
}

#[test]
fn a_place_in_files_is_known_to_its_owner_only() {
    let mut kit = Kit::start();
    let folder = kit.folder("1", true);
    let input = json!({"kind": "csv", "folder": folder});
    kit.keep(input.clone(), None);
    assert_eq!(kit.ben().kept(), json!([]));
    let foreign = kit.ben().keep(input, None);
    assert!(matches!(foreign, Answer::Invalid(_)), "{foreign:?}");
    kit.ada().let_in("group:10", None);
    assert_eq!(
        kit.ben().keep(json!({"kind": "csv"}), None),
        Answer::NotFound
    );
    let path = kit.at("/export");
    assert_eq!(kit.get(&path), Answer::NotFound);
}

#[test]
fn a_file_to_save_is_gone_after_a_while() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    kit.list();
    kit.list();
    let count = |kit: &mut Kit| {
        let asked = || acloud::db::statement(r#"SELECT count(*) FROM "offered""#).one();
        let found: Option<(i64,)> = kit.app.run(asked).expect("a count");
        found.expect("a row").0
    };
    assert_eq!(count(&mut kit), 1);
    let aged =
        || acloud::db::statement(r#"UPDATE "offered" SET "made_at" = '2020-01-01'"#).execute();
    kit.app.run(aged).expect("the file grows old");
    kit.app.run_job("planned", "").expect("the job runs");
    kit.ada();
    assert_eq!(count(&mut kit), 0);
}
