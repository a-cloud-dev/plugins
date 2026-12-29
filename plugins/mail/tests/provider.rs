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
    pub lacks: Vec<&'static str>,
    pub refuses: Vec<&'static str>,
    pub twists: bool,
    denied: String,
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
            lacks: Vec::new(),
            refuses: Vec::new(),
            twists: false,
            denied: String::new(),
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
        let mut visitor = self.server.visitor().unwrap();
        while let Ok(newer) = self.server.visitor() {
            visitor = newer;
        }
        (visitor, post.app.connect(993).unwrap())
    }

    fn without(&self, answer: Vec<u8>) -> Vec<u8> {
        if self.lacks.is_empty() && self.denied.is_empty() {
            return answer;
        }
        let mut text = String::from_utf8(answer).unwrap();
        if !self.denied.is_empty() {
            text = text.replace(
                &format!("{} OK", self.denied),
                &format!("{} NO", self.denied),
            );
        }
        for word in &self.lacks {
            text = text.replace(&format!(" {word}"), "");
        }
        if let (true, Some(start)) = (self.lacks.contains(&"UIDPLUS"), text.find("[COPYUID")) {
            let end = start + text[start..].find("] ").unwrap() + 2;
            text.replace_range(start..end, "");
        }
        text.into_bytes()
    }

    pub fn carry(&mut self, (visitor, own): &mut (Client, Client), most: usize) {
        for _ in 0..most {
            let Ok(answer) = own.received() else {
                return;
            };
            let answer = self.without(answer);
            if !answer.is_empty() && visitor.send(&answer).is_err() {
                return;
            }
            let Ok(asked) = visitor.received() else {
                return;
            };
            if asked.is_empty() && answer.is_empty() {
                return;
            }
            let text = String::from_utf8_lossy(&asked).into_owned();
            self.said.push_str(&text);
            if self.refuses.iter().any(|word| text.contains(word)) {
                text.split(' ').next().unwrap().clone_into(&mut self.denied);
                own.send(format!("{} NOOP\r\n", self.denied).as_bytes())
                    .unwrap();
                continue;
            }
            self.denied.clear();
            if self.twists && text.contains("UID COPY") {
                self.program
                    .append("Trash", "()", &format!("X-Copied: yes\r\n{}", mail("Boat")));
                let tag = text.split(' ').next().unwrap();
                own.send(format!("{tag} NOOP\r\n").as_bytes()).unwrap();
                continue;
            }
            own.send(&asked).unwrap();
        }
    }

    pub fn pass(&mut self, post: &mut Post) {
        let mut both = self.meet(post);
        self.carry(&mut both, 100_000);
    }

    pub fn cut_after(&mut self, post: &mut Post, word: &str) {
        self.call(post);
        let (visitor, mut own) = self.meet(post);
        let mut both = (visitor, own);
        loop {
            self.carry(&mut both, 1);
            if self
                .said
                .lines()
                .last()
                .is_some_and(|line| line.contains(word))
            {
                break;
            }
        }
        own = both.1;
        own.received().unwrap();
        both.0.leave().unwrap();
        post.app.run_workers().unwrap();
    }

    pub fn call(&mut self, post: &mut Post) {
        let now = "UPDATE connected SET due_at = now() - interval '1 second'";
        post.app.run(|| statement(now).execute()).unwrap();
        post.app.news_were_missed().unwrap();
    }

    pub fn again(&mut self, post: &mut Post) {
        self.call(post);
        self.pass(post);
    }

    pub fn whole(&mut self, post: &mut Post) {
        let past = "UPDATE connected SET fetched_at = now() - interval '5 minutes'";
        post.app.run(|| statement(past).execute()).unwrap();
        self.again(post);
    }
}
