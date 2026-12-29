use acloud::blobs;
use acloud::db::{Table, statement};
use acloud::host::SettingValue;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use mail::connected;
use mail::office::{self, Receiving};
use mail::smtp::Handed;
use mail::store::tables::{Address, NewAddress};
use mail::tables::{Connected, NewConnected};

pub type File<'a> = (&'a str, &'a str, &'a [u8]);

fn raw(from: &str, subject: &str, words: &str, files: &[File<'_>]) -> Vec<u8> {
    let from = match from.contains('<') {
        true => from.to_owned(),
        false => format!("<{from}>"),
    };
    let mut mail = format!(
        "From: {from}\r\nTo: <1@example.org>\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=\"edge\"\r\n\r\n\
         --edge\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{words}\r\n"
    )
    .into_bytes();
    for (name, kind, bytes) in files {
        let placed = match name.is_empty() {
            true => String::new(),
            false => format!("Content-Disposition: attachment; filename=\"{name}\"\r\n"),
        };
        let head = format!("--edge\r\nContent-Type: {kind}\r\n{placed}\r\n");
        mail.extend(head.into_bytes());
        mail.extend(*bytes);
        mail.extend(b"\r\n");
    }
    mail.extend(b"--edge--\r\n");
    mail
}

pub fn mailbox(person: &str, address: &str) -> acloud::Result<acloud::Id> {
    let now = acloud::Timestamp::now();
    let made = Connected::insert(NewConnected {
        name: String::new(),
        person: person.to_owned(),
        address: address.to_owned(),
        server: "imap.example.net".to_owned(),
        outlet: "smtp.example.net".to_owned(),
        login: address.to_owned(),
        state: "on".to_owned(),
        trouble: String::new(),
        round: 0,
        tries: 0,
        due_at: now,
        busy_until: None,
        fetched_at: None,
        copied: true,
        acquainted: true,
        resting_since: None,
        made_at: now,
    })?;
    Ok(made.id)
}

pub struct Post {
    pub app: TestApp,
    pub whose: Option<i64>,
    is_ada: bool,
}

pub fn text(words: &str) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": words}]}]})
}

pub fn letter(key: &str, to: &str, subject: &str, words: &str) -> Value {
    json!({
        "key": key, "from": "1@example.org", "to": [{"address": to}],
        "subject": subject, "body": text(words),
    })
}

impl Post {
    pub fn start() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        app.stand_ins().add_person("1", "Ada Berg");
        app.stand_ins().add_person("2", "Ben Cole");
        app.set_setting("domains", SettingValue::Text("example.org".to_owned()));
        app.run(|| {
            for person in ["1", "2"] {
                Address::insert(NewAddress {
                    domain: "example.org".to_owned(),
                    local: person.to_owned(),
                    person: person.to_owned(),
                    main: true,
                })?;
            }
            Ok(())
        })
        .expect("addresses");
        app.sign_in("1", "Ada Berg");
        Self {
            app,
            whose: None,
            is_ada: true,
        }
    }

    pub fn start_connected() -> Self {
        let mut post = Self::start();
        let choice = SettingValue::Text("own".to_owned());
        post.app.set_setting("mailboxes", choice);
        let made = post.app.run(|| mailbox("1", "1@example.org"));
        post.whose = Some(made.expect("a connected mailbox").into());
        post
    }

    pub fn owner(&self) -> String {
        self.whose
            .map_or_else(|| "1".to_owned(), |id| connected::owner(id.into()))
    }

    pub fn ada(&mut self) -> &mut Self {
        self.app.sign_in("1", "Ada Berg");
        self.is_ada = true;
        self
    }

    pub fn ben(&mut self) -> &mut Self {
        self.app.sign_in("2", "Ben Cole");
        self.is_ada = false;
        self
    }

    pub fn arrive(&mut self, from: &str, subject: &str, words: &str) -> String {
        self.arrive_with(from, subject, words, &[])
    }

    pub fn arrive_with(
        &mut self,
        from: &str,
        subject: &str,
        words: &str,
        files: &[File<'_>],
    ) -> String {
        let raw = raw(from, subject, words, files);
        let owner = self.owner();
        let mail = Handed {
            from: from
                .rsplit('<')
                .next()
                .unwrap_or(from)
                .trim_end_matches('>')
                .to_owned(),
            to: vec!["1@example.org".to_owned()],
            helo: "out.example.com".to_owned(),
            peer: "192.0.2.7".to_owned(),
            secure: true,
            proof: None,
            pieces: Vec::new(),
            last: raw,
        };
        let host = "mail.example.org".to_owned();
        let arrived = self.app.run(|| {
            if connected::is_connected(&owner) {
                let blob = blobs::store("message.eml", "message/rfc822", &mail.last)?;
                connected::arrive(&owner, blob)?;
            } else {
                let reply = office::receive(&Receiving { host, mail })?;
                assert_eq!(reply.code, 250, "{}", reply.text);
            }
            let newest = statement("SELECT max(id) FROM letter WHERE person = $1");
            newest.bind(owner).one::<(i64,)>()
        });
        arrived
            .expect("mail arrives")
            .expect("a letter")
            .0
            .to_string()
    }

    pub fn deliver_all(&mut self) {
        let now = "UPDATE parcel SET send_at = now() - interval '1 second'";
        let past = "UPDATE outgoing SET send_at = now() - interval '1 second'";
        let ids = self.app.run(|| {
            statement(now).execute()?;
            statement(past).execute()?;
            statement("SELECT id FROM parcel WHERE state = 'waiting'").rows::<(i64,)>()
        });
        for (parcel,) in ids.expect("parcels") {
            let input = json!({"parcel": parcel}).to_string();
            self.app.run_job("leave", &input).expect("it leaves");
        }
    }

    pub fn send(&mut self, method: Method, path: &str, input: &Value) -> Answer {
        let Some(id) = self.whose.filter(|_| self.is_ada) else {
            return self.app.visit(method, path, input);
        };
        let sign = if path.contains('?') { '&' } else { '?' };
        self.app
            .visit(method, &format!("{path}{sign}box={id}"), input)
    }

    pub fn post(&mut self, path: &str, input: Value) -> Answer {
        self.send(Method::Post, path, &input)
    }

    pub fn put(&mut self, path: &str, input: Value) -> Answer {
        self.send(Method::Put, path, &input)
    }

    pub fn delete(&mut self, path: &str) -> Answer {
        self.send(Method::Delete, path, &json!({}))
    }

    pub fn get(&mut self, path: &str) -> Answer {
        self.send(Method::Get, path, &json!({}))
    }

    #[track_caller]
    pub fn page(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Page(screen) => from_str(&screen.props).expect("properties are JSON"),
            other => panic!("{path} showed {other:?}"),
        }
    }

    #[track_caller]
    pub fn told(answer: Answer) -> Value {
        match answer {
            Answer::Data(value) => from_str(&value).expect("data is JSON"),
            other => panic!("answered {other:?}"),
        }
    }

    #[track_caller]
    pub fn ask(&mut self, path: &str, input: Value) -> Value {
        Self::told(self.post(path, input))
    }

    #[track_caller]
    pub fn deed(&mut self, act: &str, talks: &[&str], place: &str, value: &str) -> Value {
        let deed = json!({"act": act, "talks": talks, "place": place, "value": value});
        self.ask("/do", deed)
    }

    #[track_caller]
    pub fn subjects(&mut self, path: &str) -> Vec<String> {
        let page = self.page(path);
        let rows = page["list"]["rows"].as_array().expect("rows").clone();
        rows.iter()
            .map(|row| row["subject"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    #[track_caller]
    pub fn row(&mut self, path: &str, subject: &str) -> Value {
        let page = self.page(path);
        let rows = page["list"]["rows"].as_array().expect("rows").clone();
        let mut rows = rows.into_iter();
        rows.find(|row| row["subject"] == subject)
            .unwrap_or_else(|| panic!("no row {subject} at {path}"))
    }

    pub fn learn(&mut self) {
        while self.ask("/index", json!({}))["complete"] != true {}
    }
}

#[track_caller]
pub fn refused(answer: Answer) -> String {
    match answer {
        Answer::Invalid(found) => found[0].1.clone(),
        other => panic!("not refused: {other:?}"),
    }
}
