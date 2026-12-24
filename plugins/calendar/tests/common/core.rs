use acloud::Timestamp;
use acloud::collections::Key;
use acloud::events::platform;
use acloud::serde_json::Value;

use super::World;

fn key_of(event: &Value) -> Key {
    let part = |name: &str| event[name].as_str().unwrap();
    Key::new(part("calendarId"), part("uid"))
}

impl World {
    pub fn changed_on_a_phone(&mut self, calendar: &str) {
        self.app
            .deliver(platform::COLLECTION_CHANGED, calendar.to_owned())
            .unwrap();
    }

    pub fn ring(&mut self, event: &Value) {
        self.app.ring(&key_of(event)).unwrap();
    }

    pub fn invited(&mut self, person: &str, event: &Value, organizer: &str) {
        let key = key_of(event);
        let calendars = &mut self.app.stand_ins().calendars;
        calendars.invite(person, &key, organizer);
    }

    pub fn taken(&mut self, person: &str, from: i64, to: i64) {
        let at = Timestamp::from_unix_seconds;
        let calendars = &mut self.app.stand_ins().calendars;
        calendars.busy(person, at(from), at(to));
    }

    pub fn told_nobody(&mut self, calendar: &str, uid: &str) -> bool {
        let calendars = &self.app.stand_ins().calendars;
        calendars.was_quiet(&Key::new(calendar, uid))
    }
}
