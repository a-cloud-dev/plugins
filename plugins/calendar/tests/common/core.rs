use chrono::DateTime;

use super::World;
use crate::dav::event;

const STAMP: &str = "%Y%m%dT%H%M%SZ";

fn written(seconds: i64, form: &str) -> String {
    let at = DateTime::from_timestamp(seconds, 0).unwrap();
    at.format(form).to_string()
}

pub fn stamp(seconds: i64) -> String {
    written(seconds, STAMP)
}

pub fn local(seconds: i64) -> String {
    written(seconds, "%Y-%m-%dT%H:%M:%S")
}

impl World {
    pub fn changed_on_a_phone(&mut self) {
        let written = self.put("phone.ics", &event("phone", "20270302T090000Z", ""));
        assert_eq!(written.status, 201);
    }

    pub fn taken(&mut self, person: &str, from: i64, to: i64) {
        self.act((person, person));
        let data = event("taken", &stamp(from), "").replace(
            &format!("DTEND:{}", stamp(from)),
            &format!("DTEND:{}", stamp(to)),
        );
        let path = format!("/remote.php/dav/calendars/{person}/personal/taken.ics");
        assert_eq!(self.dav("PUT", &path, &[], &data).status, 201);
    }

    pub fn told_nobody(&mut self) -> bool {
        self.app.stand_ins().notifications.is_empty()
    }
}
