use acloud::blobs;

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
        self.app.stand_ins().mail.send_waiting();
        self.app
            .run(|| {
                use acloud::mail::{self, Purpose, Query, Selection};
                let place = mail::mailbox(Purpose::Sent)?.id;
                let page = mail::threads(&Query::in_mailbox(&place), None, 100)?;
                let mut ids: Vec<String> = page.items.into_iter().map(|one| one.message).collect();
                ids.sort_by_key(|id| id.parse::<u64>().unwrap());
                let mut all = Vec::new();
                for message in mail::messages(&ids)? {
                    let file = mail::attachment(&message.header.id, 0)?;
                    let text = String::from_utf8(blobs::get(&file.id)?.bytes()?).unwrap();
                    all.push(Sent {
                        to: message
                            .recipients
                            .into_iter()
                            .map(|one| one.address)
                            .collect(),
                        subject: message.header.subject,
                        text: message.text,
                        file: text.replace("\r\n ", ""),
                    });
                }
                for id in ids {
                    mail::remove(&Selection::message(id))?;
                }
                Ok(all)
            })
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
