use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const MANY: &str = r#"INSERT INTO "issue" ("project_id", "number", "type_id", "summary",
    "description_text", "status_id", "priority", "rank", "labels", "created_at", "updated_at", "parent_id")
    SELECT i."project_id", 100 + n, i."type_id", concat('Item ', cast(n AS text), ' ', cast($2 AS text)), '',
      i."status_id", 3, concat('z', cast(10000 + n AS text)), '[]', 1, 1, i."parent_id"
    FROM "issue" i, (SELECT cast(jsonb_array_elements_text($1) AS bigint) AS n) x
    WHERE i."summary" = 'Seed'"#;

fn filled(count: i64, letters: usize) -> World {
    let mut w = World::new();
    w.project("WEB");
    let epic = w.named("WEB", "types", "Epic");
    let made = w.send(
        "/WEB/issues",
        json!({"typeId": epic, "summary": "Harbour lights"}),
    );
    let seed = w.issue("WEB", "Seed");
    w.app
        .run(|| {
            acloud::db::statement(r#"UPDATE "issue" SET "parent_id" = $1 WHERE "id" = $2"#)
                .bind(made["id"].as_i64())
                .bind(seed)
                .execute()?;
            acloud::db::statement(MANY)
                .bind(acloud::http::Json(json!((1..=count).collect::<Vec<i64>>())))
                .bind("x".repeat(letters))
                .execute()
        })
        .expect("rows");
    w
}

fn page(w: &mut World) -> (usize, Value) {
    match w.app.visit(Method::Get, "/WEB/board", &json!({})) {
        Answer::Page(screen) => {
            let props: Value = acloud::serde_json::from_str(&screen.props).expect("props");
            (screen.props.len(), props["board"].clone())
        }
        other => panic!("not a page: {other:?}"),
    }
}

fn count(board: &Value) -> usize {
    board["issues"].as_array().expect("issues").len()
}

#[test]
fn a_board_shows_two_thousand_issues_and_says_when_there_are_more() {
    let mut w = filled(1500, 1);
    let (_, board) = page(&mut w);
    assert_eq!((count(&board), &board["cut"]), (1501, &json!(false)));
    assert_eq!(board["parents"][0]["summary"], "Harbour lights");
    assert_eq!(board["issues"][7].get("parentSummary"), None);
    assert_eq!(board["issues"][7]["parentId"], board["parents"][0]["id"]);
    assert_eq!(count(&w.read("/WEB/board")), 1000);
    let mut w = filled(2100, 1);
    let (_, board) = page(&mut w);
    assert_eq!((count(&board), &board["cut"]), (2000, &json!(true)));
}

#[test]
fn very_long_titles_shorten_the_board_and_not_the_page() {
    let mut w = filled(2100, 240);
    let (_, long) = page(&mut w);
    assert!(count(&long) > 1000, "{}", count(&long));
    let wide = r#"UPDATE "issue" SET "summary" = $1 WHERE "number" > 100"#;
    w.app
        .run(|| acloud::db::statement(wide).bind("ü".repeat(255)).execute())
        .expect("rows");
    let (bytes, board) = page(&mut w);
    assert_eq!(board["cut"], true);
    assert!(count(&board) > 1000 && bytes < 1_000_000, "{bytes}");
}
