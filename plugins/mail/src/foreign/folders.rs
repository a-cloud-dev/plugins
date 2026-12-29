use std::collections::HashSet;

use io_imap::rfc3501::list::ImapMailboxListing;
use io_imap::types::flag::FlagNameAttribute;
use io_imap::types::mailbox::Mailbox;

use crate::store::{ARCHIVE, DRAFTS, INBOX, JUNK, OWN, SENT, TRASH};

const MOST: usize = 400;
const LONGEST_NAME: usize = 200;
const LONGEST_FAR: usize = 1000;
const ORDER: [&str; 7] = [INBOX, DRAFTS, SENT, OWN, ARCHIVE, JUNK, TRASH];
const LEFT_OUT: [&str; 3] = ["\\nonexistent", "\\flagged", "\\important"];
const SAID: [(&str, &str); 6] = [
    ("\\drafts", DRAFTS),
    ("\\sent", SENT),
    ("\\junk", JUNK),
    ("\\trash", TRASH),
    ("\\archive", ARCHIVE),
    ("\\all", ARCHIVE),
];
const NAMED: [(&str, &[&str]); 5] = [
    (DRAFTS, &["drafts", "draft", "entwürfe"]),
    (
        SENT,
        &[
            "sent",
            "sent items",
            "sent messages",
            "sent mail",
            "gesendet",
            "gesendete objekte",
            "gesendete elemente",
        ],
    ),
    (
        JUNK,
        &["junk", "spam", "junk e-mail", "spamverdacht", "unerwünscht"],
    ),
    (
        TRASH,
        &[
            "trash",
            "deleted items",
            "deleted messages",
            "papierkorb",
            "gelöscht",
            "gelöschte objekte",
            "gelöschte elemente",
        ],
    ),
    (ARCHIVE, &["archive", "archiv"]),
];

#[acloud::prelude::data]
#[derive(Debug, PartialEq, Eq)]
pub struct FarPlace {
    pub far: String,
    pub name: String,
    pub kind: String,
}

struct Listed {
    far: String,
    name: String,
    said: Vec<String>,
}

impl Listed {
    fn is(&self, word: &str) -> bool {
        self.said.iter().any(|one| one == word)
    }

    fn is_named(&self, names: &[&str]) -> bool {
        names.contains(&self.name.to_lowercase().as_str())
    }
}

fn cleaned(far: &str, delimiter: Option<char>) -> String {
    let parts: Vec<String> = match delimiter {
        Some(sign) => far.split(sign).map(plain).collect(),
        None => vec![plain(far)],
    };
    let mut parts: Vec<&str> = parts.iter().map(|part| part.trim()).collect();
    parts.retain(|part| !part.is_empty());
    if parts.len() > 1 && parts[0].eq_ignore_ascii_case(INBOX) {
        parts.remove(0);
    }
    let whole = parts.join("/");
    let end = whole.floor_char_boundary(LONGEST_NAME);
    whole[..end].trim_end_matches(['/', ' ']).to_owned()
}

fn plain(part: &str) -> String {
    let kept = part.chars().filter(|sign| !sign.is_control());
    kept.map(|sign| if sign == '/' { '-' } else { sign })
        .collect()
}

fn listed(found: &ImapMailboxListing) -> Vec<Listed> {
    let all = found.iter().map(|(mailbox, delimiter, said)| {
        let far = match mailbox {
            Mailbox::Inbox => "INBOX".to_owned(),
            Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
        };
        Listed {
            name: cleaned(&far, delimiter.map(|sign| sign.inner())),
            far,
            said: said.iter().map(word).collect(),
        }
    });
    let kept = all.filter(|one| {
        let is_left_out = LEFT_OUT.iter().any(|word| one.is(word));
        let is_named = !one.name.is_empty() && one.far.len() <= LONGEST_FAR;
        !is_left_out && !one.is("\\noselect") && is_named
    });
    kept.collect()
}

fn word(said: &FlagNameAttribute<'_>) -> String {
    said.to_string().to_lowercase()
}

fn chosen(all: &[Listed]) -> Vec<Option<&'static str>> {
    let mut kinds = vec![None; all.len()];
    let mut choose = |kind: &'static str, fits: &dyn Fn(&Listed) -> bool| {
        if kinds.contains(&Some(kind)) {
            return;
        }
        let place = all.iter().position(fits);
        if let Some(place) = place.filter(|place| kinds[*place].is_none()) {
            kinds[place] = Some(kind);
        }
    };
    choose(INBOX, &|one| one.far.eq_ignore_ascii_case(INBOX));
    for (word, kind) in SAID {
        choose(kind, &|one| one.is(word));
    }
    for (kind, names) in NAMED {
        choose(kind, &|one| one.is_named(names));
    }
    kinds
}

fn apart(name: &str, taken: &mut HashSet<String>) -> String {
    let numbered = (2..).map(|number| format!("{name} {number}"));
    let mut names = std::iter::once(name.to_owned()).chain(numbered);
    let free = names.find(|one| taken.insert(one.to_lowercase()));
    free.unwrap_or_default()
}

pub fn sorted(found: &ImapMailboxListing) -> Vec<FarPlace> {
    let all = listed(found);
    let kinds = chosen(&all);
    let first = ["inbox", "drafts", "sent", "archive", "junk", "trash"];
    let mut taken: HashSet<String> = first.map(str::to_owned).into();
    let mut seen = HashSet::new();
    let folders = all.into_iter().zip(kinds).filter_map(|(one, kind)| {
        if !seen.insert(one.far.clone()) {
            return None;
        }
        let name = match kind {
            Some(_) => one.name,
            None => apart(&one.name, &mut taken),
        };
        Some(FarPlace {
            far: one.far,
            name,
            kind: kind.unwrap_or(OWN).to_owned(),
        })
    });
    let mut folders: Vec<FarPlace> = folders.collect();
    folders.sort_by_key(|one| ORDER.iter().position(|kind| *kind == one.kind));
    folders.truncate(MOST);
    folders
}
