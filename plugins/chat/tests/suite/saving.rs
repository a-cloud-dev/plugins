use acloud::serde_json::json;

use crate::kit::{Office, refused, value};

fn folder_of(office: &mut Office, person: &str) -> String {
    let mut held = office.app.stand_ins();
    let folder = held.add_folder(None, "Papers");
    held.set_owner(&folder, person);
    held.give_file(person, &folder, true);
    folder
}

fn sent(office: &mut Office) -> String {
    let mut held = office.app.stand_ins();
    held.attach("plan.txt", "text/plain", b"Bring the oars");
    drop(held);
    let said = office.say("Here");
    said["event"].as_str().expect("an event").to_owned()
}

#[test]
fn a_file_of_a_chat_is_saved_to_a_folder_as_often_as_wanted() {
    let mut office = Office::start();
    office.app.set_cloud_address("https://cloud.example.com");
    let event = sent(&mut office);
    let folder = folder_of(office.be("ben"), "ben");
    let wanted = json!({"event": event, "folder": folder});
    let first = value(office.post("/files/keep", wanted.clone()));
    let again = value(office.post("/files/keep", wanted));
    assert_eq!(
        [&first["name"], &again["name"], &first["folder"]],
        ["plan.txt", "plan (2).txt", "Papers"]
    );
    let id = first["id"].as_str().expect("an id").to_owned();
    assert!(
        first["way"]
            .as_str()
            .expect("a way")
            .ends_with(&format!("open={id}"))
    );
    let copy = office.app.run(|| {
        let mut content = String::new();
        let file = acloud::files::open(&id)?;
        std::io::Read::read_to_string(&mut file.reader(), &mut content)?;
        Ok(content)
    });
    assert_eq!(copy.expect("the copy"), "Bring the oars");
}

#[test]
fn only_who_is_in_the_chat_saves_and_only_into_an_own_folder() {
    let mut office = Office::start();
    let event = sent(&mut office);
    let folder = folder_of(&mut office, "ada");
    let wanted = json!({"event": event, "folder": folder});
    assert_eq!(
        refused(&office.be("cleo").post("/files/keep", wanted.clone())),
        404
    );
    assert_eq!(
        refused(&office.be("ben").post("/files/keep", wanted.clone())),
        422
    );
    let words = office.be("ada").say("Only words");
    let nothing = json!({"event": words["event"], "folder": folder});
    assert_eq!(refused(&office.post("/files/keep", nothing)), 404);
    office.app.stand_ins().remove_file(&folder);
    assert_eq!(refused(&office.post("/files/keep", wanted)), 422);
}
