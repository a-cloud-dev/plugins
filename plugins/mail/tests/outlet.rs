use acloud::db::statement;
use acloud::serde_json::{Value, json};
use acloud::testing::{Certificate, Client, Server};

use super::connecting::heard;
use super::kit::{Post, text};
use super::provider::Provider;

pub const HOST: &str = "smtp.web.de";
const KEY: &str = "AGJlbkB3ZWIuZGUAd29yZA==\r\n";

pub struct Outlet {
    server: Server,
}

pub fn letter(key: &str, to: &[&str], subject: &str) -> Value {
    let to: Vec<Value> = to.iter().map(|one| json!({"address": one})).collect();
    json!({"key": key, "from": "ben@web.de", "to": to, "subject": subject, "body": text("At noon")})
}

impl Outlet {
    pub fn start() -> (Post, Provider, Self) {
        let (mut post, mut provider) = Provider::start(|_| {});
        provider.pass(&mut post);
        let server = post.app.server(HOST, 465, Certificate::Valid);
        (post, provider, Self { server })
    }

    pub fn is_called(&mut self) -> bool {
        self.server.visitor().is_ok()
    }

    pub fn shut(self) {
        self.server.shut();
    }

    #[track_caller]
    pub fn asked(&mut self) -> Client {
        let mut client = self.server.visitor().unwrap();
        client.send("220 smtp.web.de\r\n").unwrap();
        assert_eq!(heard(&mut client), "EHLO [127.0.0.1]\r\n");
        client
            .send("250-smtp.web.de\r\n250-SIZE 60000000\r\n250 AUTH LOGIN PLAIN\r\n")
            .unwrap();
        assert_eq!(heard(&mut client), "AUTH PLAIN\r\n");
        client.send("334 \r\n").unwrap();
        assert_eq!(heard(&mut client), KEY);
        client
    }

    #[track_caller]
    pub fn entered(&mut self) -> Client {
        let mut client = self.asked();
        client.send("235 in\r\n").unwrap();
        client
    }

    #[track_caller]
    pub fn given(&mut self) -> (Client, String, String) {
        let mut client = self.entered();
        let mut said = String::new();
        loop {
            let some = heard(&mut client);
            assert!(!some.is_empty(), "no mail came: {said}");
            said.push_str(&some);
            if some == "DATA\r\n" {
                break;
            }
            client.send("250 good\r\n").unwrap();
        }
        client.send("354 go\r\n").unwrap();
        let mail = heard(&mut client);
        assert!(mail.ends_with("\r\n.\r\n"), "{mail}");
        (client, said, mail)
    }

    #[track_caller]
    pub fn take(&mut self) -> String {
        let (mut client, _, mail) = self.given();
        client.send("250 taken\r\n").unwrap();
        mail
    }
}

pub fn send(post: &mut Post, letter: Value) {
    post.ask("/send", letter);
    post.deliver_all();
    post.app.run_workers().unwrap();
}

pub fn time_passes(post: &mut Post) {
    let past = "UPDATE posting SET due_at = now() - interval '1 second'";
    post.app.run(|| statement(past).execute()).unwrap();
    post.app.news_were_missed().unwrap();
}

pub fn troubles(post: &mut Post) -> Vec<Value> {
    let page = post.page("/");
    page["frame"]["troubles"].as_array().unwrap().clone()
}

pub fn count(post: &mut Post, table: &'static str) -> i64 {
    let text = match table {
        "errand" => "SELECT count(*) FROM errand",
        "posting" => "SELECT count(*) FROM posting",
        _ => "SELECT count(*) FROM letter",
    };
    let found = post.app.run(|| statement(text).one::<(i64,)>());
    found.unwrap().map_or(0, |(count,)| count)
}
