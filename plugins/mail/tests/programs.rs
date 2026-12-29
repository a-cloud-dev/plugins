use std::time::Duration;

use super::kit::Post;
use acloud::testing::Client;

pub struct Program(Client);

impl Program {
    pub fn connect(post: &mut Post) -> Self {
        Self::of(post, "1", "ada")
    }

    pub fn of(post: &mut Post, person: &str, name: &str) -> Self {
        post.app.app_password(person, name, "word");
        let mut client = post.app.connect(993).unwrap();
        assert!(
            client
                .line()
                .unwrap()
                .starts_with("* OK [CAPABILITY IMAP4rev1 AUTH=PLAIN ")
        );
        let mut program = Self(client);
        let said = program.ask(&format!("LOGIN {name} word"));
        assert!(said.contains("a OK [CAPABILITY"), "{said}");
        program
    }

    fn say(&mut self, text: &str) -> String {
        self.0.send(text).unwrap();
        String::from_utf8(self.0.received().unwrap()).unwrap()
    }

    fn ask(&mut self, command: &str) -> String {
        let said = self.say(&format!("a {command}\r\n"));
        assert!(
            said.contains("\r\na ") || said.starts_with("a "),
            "{command}: {said}"
        );
        said
    }

    pub fn done(&mut self, command: &str) -> String {
        let said = self.ask(command);
        let last = said.lines().last().unwrap_or_default();
        assert!(last.starts_with("a OK"), "{command}: {said}");
        said
    }

    pub fn append(&mut self, folder: &str, flags: &str, mail: &str) -> String {
        let said = self.say(&format!("a APPEND {folder} {flags} {{{}}}\r\n", mail.len()));
        assert_eq!(said, "+ go ahead\r\n");
        self.say(&format!("{mail}\r\n"))
    }
}

pub const PLAIN: &str = "From: Lena <lena@example.com>\r\nTo: <1@example.org>\r\nSubject: Boat\r\n\
    Message-ID: <boat@example.com>\r\nDate: Tue, 3 Feb 2026 10:00:00 +0100\r\n\r\nSee you at nine.\r\n";
pub const MANY: &str = "From: =?utf-8?Q?J=C3=B6rg?= <joerg@example.com>\r\nSubject: Plan\r\n\
    MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\n\
    Content-Type: text/plain; charset=utf-8\r\n\r\nThe plan\r\n--b\r\n\
    Content-Type: application/pdf; name=\"plan.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\
    Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\r\nJVBERi0=\r\n--b--\r\n";

fn filled(post: &mut Post) -> Program {
    let mut program = Program::connect(post);
    program.append("INBOX", "()", PLAIN);
    program.append("INBOX", "(\\Seen $Work)", MANY);
    program
}

#[test]
fn a_program_lists_opens_and_reads() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    let list = program.done("LIST \"\" \"*\"");
    assert!(list.contains("* LIST (\\HasNoChildren \\Trash) \"/\" \"Trash\"\r\n"));
    assert!(list.contains("* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n"));
    let status = program.done("STATUS inbox (MESSAGES UNSEEN UIDNEXT)");
    assert!(
        status.contains("(MESSAGES 2 UNSEEN 1 UIDNEXT 3)"),
        "{status}"
    );
    let opened = program.done("SELECT INBOX");
    for wanted in [
        "* 2 EXISTS",
        "[UNSEEN 1]",
        "[UIDNEXT 3]",
        "a OK [READ-WRITE]",
    ] {
        assert!(opened.contains(wanted), "{opened}");
    }
    let heads =
        program.done("UID FETCH 1:* (FLAGS RFC822.SIZE BODY.PEEK[HEADER.FIELDS (Subject From)])");
    assert!(
        heads.contains("* 1 FETCH (UID 1 FLAGS () RFC822.SIZE "),
        "{heads}"
    );
    assert!(heads.contains(
        "BODY[HEADER.FIELDS (Subject From)] {48}\r\nFrom: Lena <lena@example.com>\r\nSubject: Boat\r\n\r\n)"
    ), "{heads}");
    assert!(
        heads.contains("* 2 FETCH (UID 2 FLAGS (\\Seen $work)"),
        "{heads}"
    );
    let body = program.done("FETCH 1 BODY[TEXT]");
    assert_eq!(
        body,
        "* 1 FETCH (FLAGS (\\Seen) BODY[TEXT] {18}\r\nSee you at nine.\r\n)\r\na OK FETCH completed\r\n"
    );
    assert!(program.done("FETCH 1 BODY[]").contains(PLAIN));
    let part = program.done("FETCH 1 BODY.PEEK[]<6.4>");
    assert!(part.contains("BODY[]<6> {4}\r\nLena)"), "{part}");
}

#[test]
fn parts_and_envelopes_are_described() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.done("SELECT INBOX");
    let shown = program.done("FETCH 1:2 (ENVELOPE BODYSTRUCTURE)");
    assert!(shown.contains(
        "ENVELOPE (\"Tue, 3 Feb 2026 10:00:00 +0100\" \"Boat\" ((\"Lena\" NIL \"lena\" \"example.com\"))"
    ), "{shown}");
    assert!(
        shown.contains("NIL NIL NIL \"<boat@example.com>\")"),
        "{shown}"
    );
    assert!(shown.contains("((\"=?utf-8?"), "{shown}");
    assert!(shown.contains(
        "BODYSTRUCTURE ((\"text\" \"plain\" (\"charset\" \"utf-8\") NIL NIL \"7bit\" 8 1 NIL NIL NIL NIL)\
         (\"application\" \"pdf\" (\"name\" \"plan.pdf\") NIL NIL \"base64\" 8 NIL \
         (\"attachment\" (\"filename\" \"plan.pdf\")) NIL NIL) \"mixed\" (\"boundary\" \"b\") NIL NIL NIL)"
    ), "{shown}");
    let parts = program.done("FETCH 2 (BODY.PEEK[1] BODY.PEEK[2] BODY.PEEK[2.MIME] BODY.PEEK[3])");
    assert!(
        parts.contains("BODY[1] {8}\r\nThe plan BODY[2] {8}\r\nJVBERi0= BODY[2.MIME] {"),
        "{parts}"
    );
    assert!(parts.contains("BODY[3] NIL)"), "{parts}");
}

#[test]
fn a_large_mail_comes_and_goes_byte_for_byte() {
    let mut post = Post::start();
    let mut program = Program::connect(&mut post);
    let line = "0123456789 all of it has to be there again\r\n".repeat(30_000);
    let mail = format!("Subject: Large\r\n\r\n{line}");
    let said = program.append("INBOX", "()", &mail);
    assert!(said.contains(" 1] APPEND completed"), "{said}");
    program.done("SELECT INBOX");
    let whole = program.done("FETCH 1 BODY.PEEK[]");
    assert_eq!(
        whole,
        format!(
            "* 1 FETCH (BODY[] {{{}}}\r\n{mail})\r\na OK FETCH completed\r\n",
            mail.len()
        )
    );
}

#[test]
fn marks_move_and_vanish() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.done("SELECT INBOX");
    let marked = program.done("STORE 1 +FLAGS (\\Flagged)");
    assert_eq!(
        marked,
        "* 1 FETCH (UID 1 FLAGS (\\Flagged))\r\na OK STORE completed\r\n"
    );
    assert_eq!(
        program.done("STORE 2 -FLAGS.SILENT ($Work)"),
        "a OK STORE completed\r\n"
    );
    assert!(
        program
            .done("UID FETCH 2 FLAGS")
            .contains("FLAGS (\\Seen))")
    );
    program.done("CREATE Travel/Norway");
    let moved = program.done("UID MOVE 1 Travel/Norway");
    assert!(moved.contains("COPYUID"), "{moved}");
    assert!(
        moved.ends_with("] moved\r\n* 1 EXPUNGE\r\na OK MOVE completed\r\n"),
        "{moved}"
    );
    assert!(program.ask("COPY 1 Nowhere").contains("a NO [TRYCREATE]"));
    program.done("STORE 1 +FLAGS.SILENT (\\Deleted)");
    assert_eq!(
        program.done("EXPUNGE"),
        "* 1 EXPUNGE\r\na OK EXPUNGE completed\r\n"
    );
    let opened = program.done("SELECT Travel/Norway");
    assert!(opened.contains("* 1 EXISTS"), "{opened}");
    assert!(
        program
            .done("FETCH 1 FLAGS")
            .contains("(FLAGS (\\Flagged))")
    );
}

#[test]
fn searching_finds_by_mark_head_and_body() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.done("SELECT INBOX");
    for (key, found) in [
        ("ALL", " 1 2"),
        ("UNSEEN", " 1"),
        ("KEYWORD $Work", " 2"),
        ("NOT KEYWORD $Work", " 1"),
        ("FROM lena", " 1"),
        ("OR FROM lena SUBJECT plan", " 1 2"),
        ("HEADER Message-ID <boat@example.com>", " 1"),
        ("HEADER Date Feb", " 1"),
        ("BODY nine", " 1"),
        ("TEXT \"the plan\" SEEN", " 2"),
        ("SENTON 3-Feb-2026", " 1"),
        ("SINCE 1-Jan-2020 2", " 2"),
        ("LARGER 100000", ""),
    ] {
        let said = program.done(&format!("SEARCH {key}"));
        assert_eq!(
            said,
            format!("* SEARCH{found}\r\na OK SEARCH completed\r\n"),
            "{key}"
        );
    }
    let said = program.done("UID SEARCH RETURN (MIN COUNT ALL) ALL");
    assert!(
        said.starts_with("* ESEARCH (TAG \"a\") UID MIN 1 COUNT 2 ALL 1:2\r\n"),
        "{said}"
    );
}

#[test]
fn an_idle_program_hears_of_a_new_mail_and_of_what_the_app_does() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.done("SELECT INBOX");
    assert_eq!(program.say("a IDLE\r\n"), "+ idling\r\n");
    post.arrive("lena@example.com", "Third", "Hello");
    assert_eq!(program.say(""), "* 3 EXISTS\r\n");
    post.app.let_pass(Duration::from_secs(121)).unwrap();
    assert_eq!(program.say(""), "* OK still here\r\n");
    assert_eq!(program.say("DONE\r\n"), "a OK IDLE completed\r\n");
}

#[test]
fn a_program_that_comes_back_hears_only_what_changed() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.append("INBOX", "()", PLAIN);
    assert!(program.done("ENABLE QRESYNC").contains("* ENABLED QRESYNC"));
    let opened = program.done("SELECT INBOX");
    let after = |name: &str| {
        let (_, rest) = opened.split_once(name).unwrap();
        rest.split(']').next().unwrap().trim().to_owned()
    };
    let (validity, seq) = (after("[UIDVALIDITY"), after("[HIGHESTMODSEQ"));
    let mut other = Program::connect(&mut post);
    other.done("SELECT INBOX");
    other.done("STORE 1 +FLAGS (\\Answered)");
    other.done("UID MOVE 2 Trash");
    program.done("UNSELECT");
    let again = program.done(&format!("SELECT INBOX (QRESYNC ({validity} {seq}))"));
    assert!(again.contains("* VANISHED (EARLIER) 2\r\n"), "{again}");
    assert!(
        again.contains("* 1 FETCH (UID 1 FLAGS (\\Answered) MODSEQ ("),
        "{again}"
    );
    assert!(!again.contains("UID 3 "), "{again}");
    let refused = program.done(&format!("STORE 1 (UNCHANGEDSINCE {seq}) +FLAGS (\\Seen)"));
    assert!(refused.contains("a OK [MODIFIED 1]"), "{refused}");
}

#[test]
fn numbers_hold_still_while_a_program_counts_with_them() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.done("SELECT INBOX");
    let mut other = Program::connect(&mut post);
    other.done("SELECT INBOX");
    other.done("UID MOVE 1 Trash");
    let said = program.done("FETCH 1:2 UID");
    assert_eq!(said, "* 2 FETCH (UID 2)\r\na OK FETCH completed\r\n");
    assert_eq!(program.done("NOOP"), "* 1 EXPUNGE\r\na OK completed\r\n");
}

#[test]
fn nobody_reads_anything_without_a_password_or_in_the_clear() {
    let mut post = Post::start();
    post.app.app_password("1", "ada", "word");
    let mut plain = Program(post.app.connect(143).unwrap());
    assert!(plain.say("").contains("STARTTLS LOGINDISABLED"));
    assert!(
        plain
            .ask("LOGIN ada word")
            .contains("a NO [PRIVACYREQUIRED]")
    );
    assert!(plain.ask("SELECT INBOX").starts_with("a BAD"));
    assert!(
        plain
            .ask("APPEND INBOX {30000}")
            .starts_with("a NO [LIMIT]")
    );
    assert_eq!(plain.ask("STARTTLS"), "a OK Begin TLS negotiation now\r\n");
    assert!(
        plain
            .ask("AUTHENTICATE PLAIN AGFkYQB3b3Jk")
            .contains("a OK")
    );

    let mut guesser = Program(post.app.connect(993).unwrap());
    for _ in 0..2 {
        assert!(
            guesser
                .say("a LOGIN ada no\r\n")
                .contains("AUTHENTICATIONFAILED")
        );
    }
    assert!(guesser.say("a LOGIN ada no\r\n").starts_with("* BYE"));
    assert!(guesser.0.is_closed());
}

#[test]
fn nobody_reaches_the_mail_of_another() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    program.done("SELECT INBOX");
    drop(program);
    post.app.app_password("2", "ben", "other");
    let mut client = Program(post.app.connect(993).unwrap());
    client.done("LOGIN ben other");
    assert!(client.done("SELECT INBOX").contains("* 0 EXISTS"));
    assert_eq!(
        client.done("UID FETCH 1:* FLAGS"),
        "a OK FETCH completed\r\n"
    );
    assert_eq!(
        client.done("UID SEARCH ALL"),
        "* SEARCH\r\na OK SEARCH completed\r\n"
    );
}

#[test]
fn nonsense_is_answered_and_floods_end() {
    let mut post = Post::start();
    let mut program = filled(&mut post);
    for bad in [
        "",
        "FETCH",
        "FETCH 1 (",
        "NONSENSE",
        "UID FETCH 0 FLAGS",
        "SEARCH FROM",
        "STORE 1 FLAGS (\\Recent)",
    ] {
        let said = program.say(&format!("a {bad}\r\n"));
        assert!(said.contains("BAD"), "{bad}: {said}");
    }
    program.done("SELECT INBOX");
    let deep = format!("SEARCH {}ALL", "NOT ".repeat(40));
    assert!(program.ask(&deep).starts_with("a BAD"));
    assert!(
        program
            .ask("SEARCH SUBJECT {99999999}")
            .starts_with("a NO [LIMIT]")
    );
    assert!(
        program
            .say("a SEARCH SUBJECT {99999+}\r\n")
            .starts_with("* BYE")
    );
    let mut stranger = Program(post.app.connect(993).unwrap());
    assert!(stranger.say(&"x".repeat(20_000)).contains("* BYE"));
}
