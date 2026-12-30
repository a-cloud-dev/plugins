use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::Kit;

const LIST: &[u8] =
    b"name,email,title\nBen Cole,b.cole@elsewhere.example,Head of Store\nDara Finch,,Driver\n";

#[test]
fn a_tick_in_another_window_during_the_take_over_does_not_open_the_list_again() {
    let mut kit = Kit::start();
    kit.account("2", "Store", None);
    let path = kit.bring("list.csv", LIST);
    let session = kit.app.session();
    let chart = kit.chart;
    let (begun, has_begun) = mpsc::channel();
    let taking = thread::spawn(move || {
        let mut other = session.open().expect("a second window");
        other.run(|| {
            statement(r#"SELECT "id" FROM "chart" WHERE "id" = $1 FOR UPDATE"#)
                .bind(chart)
                .execute()?;
            statement(r#"UPDATE "import" SET "step" = 'taken', "taken" = 2, "blob" = ''"#)
                .execute()?;
            begun.send(()).expect("the first window waits");
            thread::sleep(Duration::from_millis(1500));
            Ok(())
        })
    });
    has_begun.recv().expect("the take-over has begun");
    let same = format!("{path}/same");
    let ticked = kit.put(&same, json!({"line": 2, "joined": true}));
    taking.join().expect("no panic").expect("taken over");

    assert_eq!(ticked, Answer::NotFound);
    let shown = kit.preview(&path);
    assert_eq!(
        (&shown["step"], &shown["taken"]),
        (&json!("taken"), &json!(2))
    );
}
