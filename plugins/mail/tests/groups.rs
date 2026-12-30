use acloud::serde_json::json;

use acloud::host::SettingValue;

use super::kit::Post;

#[test]
fn a_group_is_offered_to_its_members_and_gives_their_addresses() {
    let mut post = Post::start();
    let mut people = post.app.stand_ins();
    people.add_person("3", "Mia Lund");
    people.add_group("7", "Rowing", &["1", "2", "3"]);
    people.add_group("8", "Rowing board", &["2", "3"]);
    people.add_group("9", "Rowing alone", &["1"]);
    drop(people);
    let found = Post::told(post.get("/suggest?text=row"));
    assert_eq!(
        found,
        json!([{"name": "Rowing", "address": "", "group": {"id": "7", "count": 2}}])
    );
    let all = Post::told(post.get("/suggest/group?text=7"));
    assert_eq!(
        all,
        json!([
            {"name": "Ben Cole", "address": "2@example.org"},
            {"name": "Mia Lund", "address": "mia.lund@example.org"},
        ])
    );
    let closed = post.get("/suggest/group?text=8");
    assert!(
        !matches!(closed, acloud::pages::Answer::Data(_)),
        "{closed:?}"
    );
}

#[test]
fn a_group_with_more_people_than_one_mail_takes_is_not_offered() {
    let mut post = Post::start();
    let ids: Vec<String> = (10..115).map(|id: u32| id.to_string()).collect();
    for id in &ids {
        post.app.stand_ins().add_person(id, &format!("Person {id}"));
    }
    let mut all: Vec<&str> = ids.iter().map(String::as_str).collect();
    all.push("1");
    post.app.stand_ins().add_group("7", "Everybody", &all);
    assert_eq!(Post::told(post.get("/suggest?text=every")), json!([]));
}

#[test]
fn a_chosen_file_says_whether_only_strangers_get_it() {
    let mut post = Post::start();
    let file = post.app.stand_ins().add_file(None, "plan.txt", b"May");
    post.app.stand_ins().give_file("1", &file, false);
    for (people, outside) in [
        (json!(["lena@example.com"]), true),
        (json!(["lena@example.com", "2@example.org"]), false),
        (json!([]), false),
    ] {
        let input = json!({"id": file, "people": people});
        assert_eq!(post.ask("/files/chosen", input)["outside"], outside);
    }
}

#[test]
fn a_group_is_not_offered_while_its_people_can_get_no_address() {
    let mut post = Post::start();
    let mut people = post.app.stand_ins();
    people.add_person("3", "Mia Lund");
    people.add_group("7", "Rowing", &["1", "3"]);
    drop(people);
    let nothing = SettingValue::Text(String::new());
    post.app.set_setting("domains", nothing);
    assert_eq!(Post::told(post.get("/suggest?text=row")), json!([]));
}

#[test]
fn a_file_is_chosen_whatever_the_number_of_people() {
    let mut post = Post::start();
    let file = post.app.stand_ins().add_file(None, "plan.txt", b"May");
    post.app.stand_ins().give_file("1", &file, false);
    for (count, outside) in [(100, true), (101, false)] {
        let people: Vec<String> = (0..count).map(|at| format!("p{at}@example.com")).collect();
        let input = json!({"id": file, "people": people});
        assert_eq!(post.ask("/files/chosen", input)["outside"], outside);
    }
}

#[test]
fn people_and_groups_of_the_same_name_do_not_hide_each_other() {
    let mut post = Post::start();
    let mut people = post.app.stand_ins();
    for id in 10..40 {
        people.add_person(&id.to_string(), &format!("Rowan {id}"));
    }
    for id in 50..60 {
        people.add_group(&id.to_string(), &format!("Rowing {id}"), &["1", "2"]);
    }
    drop(people);
    let found = Post::told(post.get("/suggest?text=row"));
    let found = found.as_array().unwrap();
    let groups = found.iter().filter(|one| one["group"].is_object());
    assert_eq!((groups.count(), found.len()), (3, 8));
}
