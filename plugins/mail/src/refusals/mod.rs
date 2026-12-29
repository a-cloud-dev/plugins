#[cfg(test)]
mod tests;

use crate::language::say;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Password,
    Sender,
    Unknown,
    Full,
    Large,
    Many,
    Spam,
    NoDomain,
    Unreached,
    Other,
}

pub struct Refusal<'a> {
    pub who: Option<&'a str>,
    pub cause: Cause,
    pub said: &'a str,
}

const BY_CODE: [(&str, Cause); 12] = [
    ("7.8", Cause::Password),
    ("7.9", Cause::Password),
    ("1.7", Cause::Sender),
    ("1.8", Cause::Sender),
    ("7.60", Cause::Sender),
    ("1.1", Cause::Unknown),
    ("1.10", Cause::Unknown),
    ("2.2", Cause::Full),
    ("2.3", Cause::Large),
    ("3.4", Cause::Large),
    ("4.5", Cause::Many),
    ("7.28", Cause::Many),
];

const BY_WORDS: [(Cause, &[&str]); 8] = [
    (
        Cause::Password,
        &["authentication", "username", "credentials"],
    ),
    (
        Cause::Many,
        &["too many", "too much", "rate", "daily", "sending limit"],
    ),
    (
        Cause::Spam,
        &[
            "spam",
            "blocked",
            "blacklist",
            "blocklist",
            "reputation",
            "unsolicited",
            "virus",
            "content",
        ],
    ),
    (
        Cause::Full,
        &["quota", "mailbox full", "mailbox is full", "over limit"],
    ),
    (Cause::Large, &["size", "too large", "larger", "too big"]),
    (
        Cause::Sender,
        &["sender", "not owned", "send as", "from address"],
    ),
    (
        Cause::Unknown,
        &[
            "unknown",
            "no such",
            "not exist",
            "not found",
            "recipient",
            "mailbox unavailable",
        ],
    ),
    (Cause::NoDomain, &[]),
];

fn code(said: &str) -> Option<&str> {
    let code = said.split_whitespace().nth(1)?;
    let is_code = code.split('.').count() == 3 && code.starts_with(['4', '5']);
    code.get(2..).filter(|_| is_code)
}

pub fn cause(said: &str) -> Cause {
    let lower = said.to_lowercase();
    if said
        .get(..3)
        .and_then(|code| code.parse::<u16>().ok())
        .is_none()
    {
        return match () {
            () if lower.contains("larger") => Cause::Large,
            () if lower.contains("the domain") && !lower.contains("looked up") => Cause::NoDomain,
            () => Cause::Unreached,
        };
    }
    let code = code(said);
    let by_code = BY_CODE.iter().find(|(one, _)| code == Some(one));
    let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    let by_words = || BY_WORDS.iter().find(|(_, words)| has(words));
    by_code
        .map(|(_, cause)| *cause)
        .or_else(|| by_words().map(|(cause, _)| *cause))
        .unwrap_or(Cause::Other)
}

pub fn read(reason: &str) -> Refusal<'_> {
    let split = reason.split_once(": ");
    let split = split.filter(|(who, _)| who.contains('@') && !who.contains(' '));
    let (who, said) = split.map_or((None, reason), |(who, said)| (Some(who), said));
    Refusal {
        who,
        cause: cause(said),
        said,
    }
}

impl Refusal<'_> {
    pub fn plain(&self) -> String {
        if let Some(who) = self.who {
            match self.cause {
                Cause::Unknown => {
                    return say(
                        "There is no mailbox {who}.",
                        "Das Postfach {who} gibt es nicht.",
                    )
                    .replace("{who}", who);
                }
                Cause::Full => {
                    return say("The mailbox {who} is full.", "Das Postfach {who} ist voll.")
                        .replace("{who}", who);
                }
                _ => {}
            }
        }
        let text = match self.cause {
            Cause::Password => say(
                "The mail server no longer accepts the password.",
                "Der Mailserver nimmt das Passwort nicht mehr an.",
            ),
            Cause::Sender => say(
                "This address does not belong to the account at the provider.",
                "Diese Adresse gehört beim Anbieter nicht zu diesem Konto.",
            ),
            Cause::Unknown => say(
                "This address does not exist.",
                "Diese Adresse gibt es nicht.",
            ),
            Cause::Full => say("The mailbox is full.", "Das Postfach ist voll."),
            Cause::Large => say(
                "The message is too large for the mail server.",
                "Die Nachricht ist dem Mailserver zu groß.",
            ),
            Cause::Many => say(
                "Too many messages went out in a short time. Try again later.",
                "In kurzer Zeit gingen zu viele Nachrichten hinaus. Versuch es später noch einmal.",
            ),
            Cause::Spam => say(
                "The mail server took the message for spam.",
                "Der Mailserver hielt die Nachricht für Spam.",
            ),
            Cause::NoDomain => say(
                "Nobody receives mail at this domain.",
                "Unter dieser Domain empfängt niemand Mail.",
            ),
            Cause::Unreached => say(
                "The mail server could not be reached.",
                "Der Mailserver war nicht erreichbar.",
            ),
            Cause::Other => say(
                "The mail server did not take the message.",
                "Der Mailserver hat die Nachricht nicht angenommen.",
            ),
        };
        text.to_owned()
    }
}
