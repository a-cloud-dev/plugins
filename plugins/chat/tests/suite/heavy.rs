use acloud::db;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::Json;
use acloud::serde_json::{Value, json};

use crate::kit::{Office, happened};
use crate::pier::Pier;

const LONGEST: usize = 32 * 1024;
const EVERY: i64 = 20_000;

impl Office {
    fn does_sql(&mut self, text: &'static str, words: &str, count: i64) {
        let numbers = Json((1..=count).collect::<Vec<i64>>());
        let done = self.app.run(|| {
            db::statement(text)
                .bind(words.to_owned())
                .bind(numbers)
                .execute()
                .map(drop)
        });
        done.expect("the statement runs");
    }

    fn filled_with(&mut self, count: i64, words: &str) {
        self.does_sql(
            r#"INSERT INTO "said" ("position", "event", "room", "person", "kind", "emote", "text", "shown", "replies", "edited", "redacted", "at")
                SELECT 1000 + n, 'old-' || n, "room", 'ada', 'message', false, $1, true, 0, false, false, now()
                FROM "conversation", (SELECT jsonb_array_elements_text($2::jsonb)::bigint AS n) numbers"#,
            words,
            count,
        );
        self.does_sql(
            r#"UPDATE "conversation" SET "last" = 100000 WHERE $1 <> '' AND $2::jsonb IS NOT NULL"#,
            "yes",
            1,
        );
    }

    fn in_many_chats(&mut self) {
        let topic = "Boats and ropes ".repeat(120);
        self.does_sql(
        r#"INSERT INTO "conversation" ("room", "kind", "name", "topic", "encrypted", "past", "led", "shut", "person", "made_at", "last", "heard", "key")
            SELECT 'many' || n, 'room', 'Chat ' || n, $1, false, true, false, false, 'ada', now(), 1, now(), 'many' || n
            FROM (SELECT jsonb_array_elements_text($2::jsonb)::bigint AS n) numbers"#,
        &topic,
        1200,
    );
        self.does_sql(
        r#"INSERT INTO "membership" ("room", "person", "name", "state", "power", "position", "since", "read", "notify")
            SELECT 'many' || n, 'ada', $1, 'join', 100, 1, 0, 0, 'everything'
            FROM (SELECT jsonb_array_elements_text($2::jsonb)::bigint AS n) numbers"#,
        "ada",
        1200,
    );
    }

    fn longest(&mut self) {
        self.does_sql(
            r#"UPDATE "said" SET "text" = $1 WHERE "kind" = 'message' AND $2::jsonb IS NOT NULL
                AND "position" > 20900"#,
            &long(),
            1,
        );
    }
}

fn long() -> String {
    "\"Rope\" and\ntar. ".repeat(LONGEST / 16)
}

fn ids(messages: &Value) -> Vec<String> {
    let all = messages.as_array().into_iter().flatten();
    all.filter(|message| !happened(message))
        .filter_map(|message| message["id"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_chat_with_twenty_thousand_messages_and_long_ones_opens_and_goes_back() {
    let mut office = Office::start();
    office.filled_with(EVERY, "Short words");
    office.longest();
    let path = format!("/c/{}", office.harbour);
    let mut shown = office.props(&path);
    let mut seen = ids(&shown["messages"]);
    assert_eq!(seen.last().map(String::as_str), Some("old-20000"));
    while seen.len() < 200 {
        let older = shown["older"].as_str().expect("older ones").to_owned();
        shown = office.props(&format!("{path}?before={older}"));
        let mut earlier = ids(&shown["messages"]);
        assert!(!earlier.is_empty());
        earlier.append(&mut seen);
        seen = earlier;
    }
    let first = EVERY - i64::try_from(seen.len()).expect("a number");
    let wanted: Vec<String> = (first + 1..=EVERY).map(|n| format!("old-{n}")).collect();
    assert_eq!(seen, wanted);
    let around = office.props(&format!("{path}?at=old-19950"));
    assert!(ids(&around["messages"]).contains(&"old-19950".to_owned()));
    let many = office.props(&format!("{path}?pages=5"));
    assert!(!ids(&many["messages"]).is_empty());
}

#[test]
fn long_messages_are_pinned_saved_quoted_found_and_answered() {
    let mut office = Office::start();
    office.filled_with(100, &long());
    for number in 1..=40 {
        let event = format!("old-{number}");
        office.does("pin", json!({"event": event, "on": true}));
        office.does("save", json!({"event": event, "on": true}));
        let quote = json!({"reply_to": event});
        office.say_with(&format!("Answer {number}"), quote);
    }
    let shown = office.props(&format!("/c/{}", office.harbour));
    assert_eq!(shown["pins"].as_array().map(Vec::len), Some(40));
    assert_eq!(
        office.props("/later")["saved"].as_array().map(Vec::len),
        Some(40)
    );
    office.does_sql(
        r#"UPDATE "said" SET "text" = "text" || $1 WHERE "event" LIKE 'old-%' AND $2::jsonb IS NOT NULL"#,
        " Needle",
        1,
    );
    let found = office.props("/search?query=needle");
    let found = found["hits"].as_array().expect("hits");
    assert!(found.len() >= 40);
    let text = found[0]["message"]["text"].as_str().expect("words");
    assert!(text.contains("Needle") && text.starts_with('…'));
    office.does_sql(
        r#"UPDATE "said" SET "root" = 'old-1', "shown" = false WHERE "event" LIKE 'old-%' AND "event" <> 'old-1'
            AND $1 <> '' AND $2::jsonb IS NOT NULL"#,
        "yes",
        1,
    );
    let path = format!("/c/{}?thread=old-1", office.harbour);
    let shown = office.props(&path);
    assert!(!ids(&shown["thread"]["messages"]).is_empty());
    assert!(shown["thread"]["older"].is_string());
}

#[test]
fn a_person_with_many_chats_with_long_topics_sees_the_list() {
    let mut office = Office::start();
    office.in_many_chats();
    let shown = office.props("/");
    assert_eq!(shown["frame"]["rooms"].as_array().map(Vec::len), Some(500));
    office.post("/here", json!({"active": true}));
}

#[test]
fn other_programs_get_a_heavy_chat_in_parts() {
    let mut pier = Pier::new();
    for number in 0..30 {
        let words = json!({"msgtype": "m.text", "body": long()});
        pier.says(&format!("long-{number}"), &words);
    }
    let (room, _) = pier.news("");
    let told = room["timeline"]["events"].as_array().expect("events");
    assert!(!told.is_empty());
    assert_eq!(room["timeline"]["limited"], true);
    let mut from = room["timeline"]["prev_batch"]
        .as_str()
        .expect("a mark")
        .to_owned();
    let mut count = told
        .iter()
        .filter(|one| one["type"] == "m.room.message")
        .count();
    let ben = pier.ben.clone();
    while count < 30 {
        let line = format!(
            "GET /rooms/{}/messages?dir=b&limit=100&from={from}",
            pier.room
        );
        let page = pier.town.does(&ben, &line, &Value::Null);
        let chunk = page["chunk"].as_array().expect("events");
        assert!(!chunk.is_empty());
        count += chunk
            .iter()
            .filter(|one| one["type"] == "m.room.message")
            .count();
        from = page["end"].as_str().unwrap_or_default().to_owned();
    }
    assert_eq!(count, 30);
    let answer = pier.visit(Method::Get, &format!("/c/{}", pier.bare()), &json!({}));
    assert!(matches!(answer, Answer::Page(_)));
}

#[test]
fn many_heavy_chats_reach_other_programs_in_one_answer_that_fits() {
    let mut pier = Pier::new();
    let ada = pier.ada.clone();
    for room in 0..12 {
        let wanted = json!({"name": format!("Pier {room}"), "invite": []});
        let made = pier.town.does(&ada, "POST /createRoom", &wanted);
        let id = made["room_id"].as_str().expect("a room").to_owned();
        for number in 0..8 {
            let line = format!("PUT /rooms/{id}/send/m.room.message/{room}-{number}");
            let words = json!({"msgtype": "m.text", "body": long()});
            pier.town.does(&ada, &line, &words);
        }
    }
    let news = pier.town.does(&ada, "GET /sync", &Value::Null);
    let joined = news["rooms"]["join"].as_object().expect("rooms");
    assert_eq!(joined.len(), 13);
    let size = news.to_string().len();
    assert!(size < 1_000_000, "{size}");
    let is_open = |room: &Value| {
        room["timeline"]["limited"] == true && room["timeline"]["prev_batch"].is_string()
    };
    assert!(joined.values().any(is_open));
}

#[test]
fn a_page_with_everything_at_its_largest_still_fits_into_one_answer() {
    let mut office = Office::start();
    let words = "Möwen \"über\" dem Kai\n".repeat(170);
    office.filled_with(700, &words);
    office.in_many_chats();
    office.does_sql(
        r#"UPDATE "said" SET "root" = 'old-600', "shown" = false WHERE "position" BETWEEN 1200 AND 1400
            AND $1 <> '' AND $2::jsonb IS NOT NULL"#,
        "yes",
        1,
    );
    office.does_sql(
        r#"UPDATE "said" SET "quoted" = 'old-' || ("position" - 1200) WHERE "position" > 1450
            AND $1 <> '' AND $2::jsonb IS NOT NULL"#,
        "yes",
        1,
    );
    office.does_sql(
        r#"INSERT INTO "membership" ("room", "person", "name", "state", "power", "position", "since", "read", "notify")
            SELECT "room", 'mate-' || n, $1 || n, 'join', 0, 1, 0, 0, 'everything'
            FROM "conversation", (SELECT jsonb_array_elements_text($2::jsonb)::bigint AS n) numbers
            WHERE "name" = 'harbour'"#,
        "Somebody with a name of usual length ",
        2000,
    );
    for number in 1..=100 {
        office.does("pin", json!({"event": format!("old-{number}"), "on": true}));
    }
    let path = format!("/c/{}?thread=old-600&pages=5", office.harbour);
    let shown = office.props(&path);
    let parts = ["frame", "messages", "thread", "pins", "head"];
    let sizes = parts.map(|part| (part, shown[part].to_string().len()));
    assert!(shown.to_string().len() < 900_000, "{sizes:?}");
    assert_eq!(shown["pins"].as_array().map(Vec::len), Some(100));
    assert_eq!(shown["head"]["people"], 2002);
    let members = shown["head"]["members"].as_array().expect("members");
    assert_eq!(members.len(), 500);
    assert!(members.iter().any(|member| member["person"] == "ada"));
}

#[test]
fn sorting_by_name_says_when_it_covers_only_the_newest_files() {
    let mut office = Office::start();
    office.filled_with(1100, "A plan");
    office.does_sql(
r#"UPDATE "said" SET "node" = $1 || "position" WHERE "event" LIKE 'old-%' AND $2::jsonb IS NOT NULL"#,
        "far-",
        1,
    );
    let path = format!("/c/{}?panel=files", office.harbour);
    let by_time = office.props(&path)["files"].clone();
    assert_eq!(
        (&by_time["total"], &by_time["partly"]),
        (&json!(1100), &json!(false))
    );
    let by_name = office.props(&format!("{path}&sort=name"))["files"].clone();
    assert_eq!(
        (&by_name["total"], &by_name["partly"]),
        (&json!(1000), &json!(true))
    );
}
