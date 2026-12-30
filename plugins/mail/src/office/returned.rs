use acloud::blobs;
use acloud::log;
use acloud::prelude::*;

use crate::letter::{self, Letter, new_id};
use crate::mailbox::{self, Contact, Folders};
use crate::mime;
use crate::notices;
use crate::people::Me;
use crate::store::{self, Placed, Turn};

const HEAD: u32 = 64 * 1024;

pub struct Returned {
    pub address: String,
    pub reason: String,
}

pub struct Undelivered<'a> {
    pub person: &'a str,
    pub sender: &'a str,
    pub blob: &'a str,
    pub is_german: bool,
    pub is_given_up: bool,
}

type Words = (&'static str, &'static str);

const NOBODY: Words = (
    "This address does not exist, or it no longer takes mail.",
    "Diese Adresse gibt es nicht, oder sie nimmt keine E-Mails mehr an.",
);
const FULL: Words = ("The mailbox is full.", "Das Postfach ist voll.");
const LARGE: Words = (
    "The message is larger than the other mail server takes.",
    "Die Nachricht ist größer, als der andere Mailserver annimmt.",
);
const UNWANTED: Words = (
    "The other mail server refused the message.",
    "Der andere Mailserver hat die Nachricht abgelehnt.",
);
const NO_MAIL: Words = (
    "The domain does not take mail. Is the address spelled right?",
    "Diese Domain nimmt keine E-Mails an. Ist die Adresse richtig geschrieben?",
);
const NO_DOMAIN: Words = (
    "There is no such domain. Is the address spelled right?",
    "Diese Domain gibt es nicht. Ist die Adresse richtig geschrieben?",
);
pub const UNSIGNED: &str = "The mail could not be signed yet";
const NO_SIGNATURE: Words = (
    "The message could not be signed. Whoever manages your a.cloud sees this in Mail.",
    "Die Nachricht konnte nicht signiert werden. Wer deine a.cloud verwaltet, sieht das in Mail.",
);
const NO_ANSWER: Words = (
    "The other mail server could not be reached for five days.",
    "Der andere Mailserver war fünf Tage lang nicht zu erreichen.",
);

const ANSWER: Words = ("The answer was:", "Die Antwort lautete:");
const LOST: Words = (
    "Your message did not reach these people:",
    "Deine Nachricht ist bei diesen Personen nicht angekommen:",
);
const DELAYED: Words = (
    "Your message has not reached these people yet. Mail goes on trying for five days in all, \
     you need not send it again:",
    "Deine Nachricht ist bei diesen Personen noch nicht angekommen. Mail versucht es insgesamt \
     fünf Tage lang weiter, du musst sie nicht noch einmal schicken:",
);

fn explained(reason: &str) -> Words {
    if reason == UNSIGNED {
        return NO_SIGNATURE;
    }
    let has = |codes: &[&str]| {
        let mut words = reason.split_whitespace().take(3);
        words.any(|word| codes.contains(&word))
    };
    if has(&["5.1.1", "5.1.0", "5.1.3", "5.1.6", "5.2.1"]) {
        return NOBODY;
    }
    if has(&["5.2.2", "4.2.2", "552"]) && !has(&["5.3.4", "5.2.3"]) {
        return FULL;
    }
    if has(&["5.3.4", "5.2.3"]) || reason.contains("larger than") {
        return LARGE;
    }
    if reason.contains("does not accept mail") {
        return NO_MAIL;
    }
    if reason.contains("could not be found") {
        return NO_DOMAIN;
    }
    match reason.as_bytes().first() {
        Some(b'5') => UNWANTED,
        _ => NO_ANSWER,
    }
}

fn text(from: &Undelivered<'_>, refused: &[Returned]) -> String {
    let say = |words: Words| if from.is_german { words.1 } else { words.0 };
    let mut text = say(match from.is_given_up {
        true => LOST,
        false => DELAYED,
    })
    .to_owned();
    for one in refused {
        let known = match from.is_given_up || one.reason == UNSIGNED {
            true => format!("{}\n", say(explained(&one.reason))),
            false => String::new(),
        };
        let is_said = one.reason.starts_with(|first: char| first.is_ascii_digit());
        let answer = match is_said {
            true => format!("{} {}", say(ANSWER), one.reason),
            false => String::new(),
        };
        text.push_str(&format!("\n\n{}\n{known}{answer}", one.address));
    }
    text.push('\n');
    text
}

fn is_told(person: &str, letter: i64) {
    let told = acloud::db::attempt(|| {
        mailbox::on_behalf_of(person, || {
            notices::send(&Me::load()?, &Folders::load()?, &letter.to_string())
        })
    });
    if let Err(error) = told {
        log::error!("nobody was told of a returned mail: {error}");
    }
}

pub fn give_back(from: &Undelivered<'_>, refused: &[Returned]) -> Result<()> {
    let head = blobs::get(from.blob)?.read(0, HEAD)?;
    let envelope = mime::envelope(&head);
    let host = store::host()?;
    let title = match (from.is_given_up, from.is_german) {
        (true, true) => "Nicht zugestellt: ",
        (true, false) => "Not delivered: ",
        (false, true) => "Verzögert: ",
        (false, false) => "Delayed: ",
    };
    let who = |name: &str, address: String| Contact {
        name: name.to_owned(),
        address,
    };
    let daemon = format!("mailer-daemon@{host}");
    let blob = letter::write(&Letter {
        message_id: new_id(&daemon),
        from: who("Mail", daemon),
        to: vec![who("", from.sender.to_owned())],
        cc: Vec::new(),
        bcc: Vec::new(),
        subject: format!("{title}{}", envelope.subject),
        text: text(from, refused),
        html: None,
        references: envelope.id.iter().cloned().collect(),
        parent: envelope.id,
        files: Vec::new(),
        date: Timestamp::now(),
        is_automatic: true,
    })?;
    let placed = Placed {
        folder: store::of_kind(from.person, store::INBOX)?.id.into(),
        ..Placed::default()
    };
    let turn = Turn::take(from.person)?;
    if let Some(added) = store::add(&turn, &store::prepare(blob)?, &placed)? {
        is_told(from.person, added.letter);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        FULL, LARGE, NO_ANSWER, NO_DOMAIN, NO_MAIL, NO_SIGNATURE, NOBODY, UNSIGNED, UNWANTED,
        explained,
    };

    #[test]
    fn a_reason_is_said_in_plain_words() {
        for (reason, wanted) in [
            ("550 5.1.1 The email account does not exist", NOBODY),
            ("552 5.2.2 over quota", FULL),
            ("552 5.3.4 too big", LARGE),
            ("the message is larger than the other server takes", LARGE),
            ("the domain does not accept mail", NO_MAIL),
            ("the domain could not be found", NO_DOMAIN),
            ("554 5.7.1 looks like spam", UNWANTED),
            ("451 4.7.1 later", NO_ANSWER),
            ("the connection broke off", NO_ANSWER),
            (UNSIGNED, NO_SIGNATURE),
        ] {
            assert_eq!(explained(reason), wanted, "{reason}");
        }
    }
}
