use acloud::blobs::Blob;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::kit::{Post, letter, refused};

const FILES: [super::kit::File<'static>; 3] = [
    ("plan.txt", "text/plain", b"first"),
    ("plan.txt", "text/plain", b"second"),
    ("map.txt", "text/plain", b"third"),
];

fn folder(post: &mut Post) -> String {
    let folder = post.app.stand_ins().add_folder(None, "Papers");
    post.app.stand_ins().give_file("1", &folder, true);
    folder
}

fn inside(post: &mut Post, folder: &str) -> Vec<(String, String)> {
    let read = |file: &Blob| {
        let bytes = file.bytes()?;
        Ok::<_, acloud::Error>(String::from_utf8_lossy(&bytes).into_owned())
    };
    let all = post.app.run(|| {
        let entries = acloud::files::all(Some(folder))?;
        let all = entries.into_iter();
        all.map(|one| Ok((one.name.clone(), read(&one.open()?)?)))
            .collect::<acloud::Result<Vec<_>>>()
    });
    let mut all = all.expect("the folder can be read");
    all.sort();
    all
}

fn whole(message: &str, folder: &str) -> Value {
    json!({"message": message, "files": [], "folder": folder})
}

#[test]
fn all_files_of_a_mail_go_into_one_folder_and_no_name_is_lost() {
    let mut post = Post::start();
    let folder = folder(&mut post);
    let id = post.arrive_with("lena@example.com", "Boat", "See", &FILES);

    let input = json!({"message": id, "files": [0, 1, 2], "folder": folder});
    let kept = post.ask("/keep", input);

    assert_eq!(kept["count"], 3);
    assert_eq!(kept["folder"], "Papers");
    assert_eq!(
        kept["way"],
        format!("https://cloud.example.test/files/folders/{folder}")
    );
    let found = inside(&mut post, &folder);
    let found: Vec<_> = found
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("map.txt", "third"),
            ("plan (2).txt", "second"),
            ("plan.txt", "first")
        ]
    );

    let one = post.ask(
        "/keep",
        json!({"message": id, "files": [2], "folder": folder}),
    );
    assert_eq!(one["name"], "map (2).txt");
    assert!(
        one["way"]
            .as_str()
            .unwrap()
            .contains("/files/search?q=map%20%282%29.txt&open=")
    );
}

#[test]
fn a_mail_is_saved_whole_under_its_subject() {
    let mut post = Post::start();
    let folder = folder(&mut post);
    let id = post.arrive("lena@example.com", "Boat: a/b \"keys\"", "In the shed");
    let kept = post.ask("/keep", whole(&id, &folder));
    assert_eq!(kept["name"], "Boat a b keys.eml");
    let bare = post.arrive("lena@example.com", "..", "In the shed");
    assert_eq!(post.ask("/keep", whole(&bare, &folder))["name"], "mail.eml");
    let found = inside(&mut post, &folder);
    assert!(found[0].1.contains("Subject: Boat: a/b"));
    assert!(found[0].1.contains("In the shed"));
}

#[test]
fn a_folder_that_is_gone_is_asked_for_again() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "In the shed");
    let words = refused(post.post("/keep", whole(&id, "4711")));
    assert_eq!(words, "This folder is no longer there. Choose another one.");
    let folder = folder(&mut post);
    assert_eq!(
        post.post("/keep", whole("999999", &folder)),
        Answer::NotFound
    );
}

#[test]
fn a_file_from_files_says_where_it_lies_or_is_copied() {
    let mut post = Post::start();
    let folder = folder(&mut post);
    let file = post
        .app
        .stand_ins()
        .add_file(Some(&folder), "Plan & map.txt", b"May");
    let chosen = post.ask("/files/chosen", json!({"id": file}));
    assert_eq!(chosen["name"], "Plan & map.txt");
    assert_eq!(
        chosen["way"],
        format!("https://cloud.example.test/files/search?q=Plan%20%26%20map.txt&open={file}")
    );
    assert_eq!(
        post.post("/files/chosen", json!({"id": "4711"})),
        Answer::NotFound
    );
    assert_eq!(
        post.post("/files/chosen", json!({"id": folder})),
        Answer::NotFound
    );

    let mut copy = letter("a", "lena@example.com", "Plan", "Here");
    copy["drive"] = json!([file]);
    assert_eq!(
        post.ask("/drafts", copy)["files"][0]["name"],
        "Plan & map.txt"
    );
}

#[test]
fn an_address_without_a_lock_is_not_linked() {
    let mut post = Post::start();
    post.app.set_cloud_address("http://cloud.example.test");
    let folder = folder(&mut post);
    let file = post
        .app
        .stand_ins()
        .add_file(Some(&folder), "plan.txt", b"May");
    assert_eq!(post.ask("/files/chosen", json!({"id": file}))["way"], "");
}

#[test]
fn long_and_refused_names_are_made_to_fit_and_one_name_can_come_often() {
    let mut post = Post::start();
    let folder = folder(&mut post);
    let long = format!("{}.pdf", "\u{8239}".repeat(100));
    let files: [super::kit::File<'_>; 4] = [
        ("one.txt", "text/plain", b"1"),
        ("a.part", "text/plain", b"2"),
        (&long, "application/pdf", b"3"),
        ("\u{200e}two\u{200f}.txt", "text/plain", b"4"),
    ];
    let id = post.arrive_with("lena@example.com", "Boat", "See", &files);
    for _ in 0..2 {
        let input = json!({"message": id, "files": [0, 1, 2, 3], "folder": folder});
        let kept = post.ask("/keep", input);
        assert_eq!((&kept["count"], &kept["failed"]), (&json!(4), &json!([])));
    }
    let names: Vec<String> = inside(&mut post, &folder)
        .into_iter()
        .map(|one| one.0)
        .collect();
    assert!(names.iter().all(|name| name.len() <= 250));
    for name in [
        "a.part_",
        "a (2).part_",
        "one (2).txt",
        "two.txt",
        "two (2).txt",
    ] {
        assert!(names.contains(&name.to_owned()), "{name} in {names:?}");
    }
    let long = names.iter().filter(|name| name.starts_with('\u{8239}'));
    assert!(long.clone().all(|name| name.ends_with(".pdf")));
    assert_eq!(long.filter(|name| name.ends_with(" (2).pdf")).count(), 1);

    let same: Vec<super::kit::File<'_>> = vec![("map.txt", "text/plain", b"5"); 25];
    let id = post.arrive_with("lena@example.com", "Maps", "See", &same);
    for some in [(0..20).collect::<Vec<u32>>(), (20..25).collect()] {
        let count = some.len();
        let input = json!({"message": id, "files": some, "folder": folder});
        assert_eq!(post.ask("/keep", input)["count"], count);
    }
    let maps = inside(&mut post, &folder);
    let maps = maps.iter().filter(|(name, _)| name.starts_with("map"));
    assert_eq!(maps.filter(|(name, _)| name.ends_with(").txt")).count(), 24);
}

#[test]
fn a_file_that_cannot_be_saved_is_named_and_the_others_are_there() {
    let mut post = Post::start();
    let folder = folder(&mut post);
    let id = post.arrive_with("lena@example.com", "Boat", "See", &FILES);
    let input = json!({"message": id, "files": [0, 9, 2], "folder": folder});
    let kept = post.ask("/keep", input);
    assert_eq!(
        (&kept["count"], &kept["failed"]),
        (&json!(2), &json!(["10"]))
    );
    assert_eq!(inside(&mut post, &folder).len(), 2);
}

#[test]
fn a_sent_mail_is_saved_without_its_hidden_receivers() {
    let mut post = Post::start();
    let folder = folder(&mut post);
    let mut mail = letter("k", "lena@example.com", "Boat", "In the shed");
    mail["bcc"] = json!([{"name": "", "address": "mia@example.net"}]);
    post.ask("/send", mail);
    post.deliver_all();
    let id = newest(&mut post);
    post.ask("/keep", whole(&id, &folder));
    let found = inside(&mut post, &folder);
    assert!(found[0].1.contains("In the shed"));
    assert!(!found[0].1.contains("mia@"), "{}", found[0].1);
}

fn newest(post: &mut Post) -> String {
    let newest = || acloud::db::statement("SELECT max(id) FROM letter").one::<(i64,)>();
    let (id,) = post.app.run(newest).unwrap().unwrap();
    id.to_string()
}
