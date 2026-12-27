use std::thread;
use std::time::Duration;

use acloud::db::statement;
use acloud::http::Method;
use acloud::serde_json::json;

use crate::common::{BEN, World};

#[test]
fn a_calendar_deleted_while_it_is_shown_takes_only_itself_away() {
    for address in ["/calendars", "/"] {
        let mut w = World::new();
        let band = json!({"name": "Band", "color": "#3d9a5b"});
        let made = w.call(Method::Post, "/calendars", &band);
        let annas = made["id"].as_str().expect("an id").to_owned();
        w.share(&annas, "view");
        w.act(BEN);
        let session = w.app.session();
        let look = move || {
            let mut other = World {
                read_mails: 0,
                app: session.open().expect("a second session"),
            };
            if address == "/" {
                other.page(address)
            } else {
                other.read(address)
            }
        };

        let looking = w.app.run(|| {
            statement(r#"DELETE FROM "calendar" WHERE "id" = $1"#)
                .bind(annas.parse::<acloud::Id>().expect("an id"))
                .execute()?;
            let looking = thread::spawn(look);
            thread::sleep(Duration::from_millis(1500));
            Ok(looking)
        });

        let seen = looking.expect("deleted").join().expect("an answer");
        assert!(seen.to_string().contains("Personal"), "{address}: {seen}");
        assert!(!w.read("/calendars").to_string().contains("Band"));
    }
}

#[test]
fn a_second_step_of_an_export_goes_on_where_the_first_one_ended() {
    let mut w = World::new();
    let own = w.own();
    let begun = w.call(Method::Post, "/exports", &json!({"calendar": own}));
    let path = format!("/exports/{}", begun["id"]);
    let session = w.app.session();
    let step = move || {
        let mut other = World {
            read_mails: 0,
            app: session.open().expect("a second session"),
        };
        other.call(Method::Post, &path, &json!({}))
    };

    let stepping = w.app.run(|| {
        statement(r#"UPDATE "export" SET "state" = jsonb_set("state", '{sheets,0,read}', '77')"#)
            .execute()?;
        let stepping = thread::spawn(step);
        thread::sleep(Duration::from_millis(1500));
        Ok(stepping)
    });
    stepping.expect("written").join().expect("an answer");

    let kept = w.app.run(|| {
        statement(r#"SELECT 1 FROM "export" WHERE "state" #> '{sheets,0,read}' = '77'"#).execute()
    });
    assert_eq!(kept.expect("read"), 1);
}
