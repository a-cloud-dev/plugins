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
