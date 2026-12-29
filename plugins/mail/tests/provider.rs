use acloud::db::statement;
use acloud::serde_json::json;
use acloud::testing::{Certificate, Client, Server};

use super::connecting::{add, allow, enter};
use super::kit::Post;
use super::programs::Program;

pub struct Provider {
    server: Server,
    pub program: Program,
    pub said: String,
    pub id: i64,
}

pub fn mail(subject: &str) -> String {
    format!(
        "From: Lena <lena@example.com>\r\nTo: <ben@web.de>\r\nSubject: {subject}\r\n\
         Message-ID: <{subject}@example.com>\r\n\r\nAbout {subject}.\r\n"
    )
}

impl Provider {
    pub fn start(fill: impl FnOnce(&mut Program)) -> (Post, Self) {
        let mut post = Post::start();
        allow(&mut post, "own");
        let mut program = Program::of(&mut post, "2", "ben@web.de");
        fill(&mut program);
        let server = post.app.server("imap.web.de", 993, Certificate::Valid);
        let id = add(&mut post, "ben@web.de");
        enter(&mut post, id, json!({"password": "word"}));
        post.whose = Some(id);
        let provider = Self {
            server,
            program,
            said: String::new(),
            id,
        };
        (post, provider)
    }

    pub fn owner(&self) -> String {
        mail::connected::owner(self.id.into())
    }

    pub fn visited(&mut self) -> bool {
        self.server.visitor().is_ok()
    }

    pub fn meet(&mut self, post: &mut Post) -> (Client, Client) {
        let visitor = self.server.visitor().unwrap();
        (visitor, post.app.connect(993).unwrap())
    }

    pub fn carry(&mut self, (visitor, own): &mut (Client, Client), most: usize) {
        for _ in 0..most {
            let Ok(answer) = own.received() else {
                return;
            };
            if !answer.is_empty() && visitor.send(&answer).is_err() {
                return;
            }
            let Ok(asked) = visitor.received() else {
                return;
            };
            if asked.is_empty() && answer.is_empty() {
                return;
            }
            self.said.push_str(&String::from_utf8_lossy(&asked));
            own.send(&asked).unwrap();
        }
    }

    pub fn pass(&mut self, post: &mut Post) {
        let mut both = self.meet(post);
        self.carry(&mut both, 100_000);
    }

    pub fn again(&mut self, post: &mut Post) {
        let now = "UPDATE connected SET due_at = now() - interval '1 second'";
        post.app.run(|| statement(now).execute()).unwrap();
        post.app.news_were_missed().unwrap();
        self.pass(post);
    }
}
