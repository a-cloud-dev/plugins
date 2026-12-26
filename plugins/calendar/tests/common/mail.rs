use acloud::serde_json::{Value, json};

use super::{World, fields};

pub fn person(name: &str, email: &str, role: &str) -> Value {
    json!({"name": name, "email": email, "roles": [role], "participationStatus": if role == "owner" { "accepted" } else { "needs-action" }, "kind": "individual"})
}

pub struct Sent {
    pub to: Vec<String>,
    pub subject: String,
    pub text: String,
    pub file: String,
}

impl World {
    pub fn sent(&mut self) -> Vec<Sent> {
        let mut stand_ins = self.app.stand_ins();
        stand_ins.mail.send_waiting();
        let all = stand_ins.mail.sent();
        let new = all.iter().skip(self.read_mails).map(|draft| {
            let (bytes, _) = stand_ins.blob(&draft.attachments[0].blob).unwrap();
            Sent {
                to: draft
                    .recipients
                    .iter()
                    .map(|one| one.address.clone())
                    .collect(),
                subject: draft.subject.clone(),
                text: draft.text.clone(),
                file: String::from_utf8_lossy(bytes).replace("\r\n ", ""),
            }
        });
        let new: Vec<Sent> = new.collect();
        self.read_mails += new.len();
        new
    }

    pub fn arrives(&mut self, from: &str, text: &str) -> bool {
        self.app
            .run(|| calendar::api::dates::arrived(text.to_owned(), from.to_owned()))
            .unwrap()
    }
}

pub fn with_guests(w: &mut World, title: &str, guests: &[&str]) -> Value {
    let me = w.page("/")["me"].clone();
    let mut meeting = fields(title, "2027-03-02T09:00:00");
    let mut people = json!({
        "me": person("Anna Berg", me["addresses"][0].as_str().unwrap(), "owner")
    });
    for guest in guests {
        people[*guest] = person("", guest, "attendee");
    }
    meeting["participants"] = people;
    meeting
}
