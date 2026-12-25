use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::drawn;
use crate::farewell;
use crate::filters;
use crate::mailbox::{self, Letter};
use crate::people;
use crate::proof::Outcome;
use crate::tables::{NewSubscription, Subscription};

const WORDS: [&str; 3] = ["unsubscribe", "abmelden", "abbestellen"];
const LONGEST: usize = 2000;
const MOST: usize = 300;
const RECENT: i64 = 30 * 86_400;
const COUNTED: usize = 200;

#[data]
pub struct SubscriptionRow {
    pub address: String,
    pub name: String,
    pub link: String,
    pub last_at: Timestamp,
    pub blocked: bool,
    pub count: u32,
    pub at_once: bool,
    pub left: String,
    pub ignored: bool,
}

pub struct WayOut {
    pub link: String,
    pub at_once: bool,
}

struct Recent(Vec<(String, i64)>);

impl Recent {
    fn read(text: &str) -> Self {
        let held = text.split_whitespace().filter_map(|one| {
            let (id, at) = one.rsplit_once('@')?;
            Some((id.to_owned(), at.parse().ok()?))
        });
        Self(held.collect())
    }

    fn young(mut self) -> Self {
        let oldest = Timestamp::now().unix_seconds() - RECENT;
        self.0.retain(|(_, at)| *at >= oldest);
        self
    }

    fn with(mut self, message: &str, at: Timestamp) -> String {
        if !self.0.iter().any(|(id, _)| id == message) {
            self.0.push((message.to_owned(), at.unix_seconds()));
        }
        self.0.sort_by_key(|(_, at)| std::cmp::Reverse(*at));
        let mut young = self.young().0;
        young.truncate(COUNTED);
        let written: Vec<String> = young.iter().map(|(id, at)| format!("{id}@{at}")).collect();
        written.join(" ")
    }
}

fn fits(link: &str) -> bool {
    link.starts_with("https://") && link.len() < LONGEST && !link.contains(char::is_whitespace)
}

fn says_so(words: &str) -> bool {
    let words = words.to_lowercase();
    WORDS.iter().any(|word| words.contains(word))
}

fn in_drawn(piece: &Value) -> Option<String> {
    match piece {
        Value::Array(pieces) => pieces.iter().find_map(in_drawn),
        Value::Object(fields) => {
            let field = |name: &str| fields.get(name).and_then(Value::as_str);
            if let (Some(words), Some(link)) = (field("text"), field("link"))
                && fits(link)
                && (says_so(words) || says_so(link))
            {
                return Some(link.to_owned());
            }
            fields.values().find_map(in_drawn)
        }
        _ => None,
    }
}

fn in_text(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate().rev() {
        if !says_so(line) {
            continue;
        }
        let near = lines[at..].iter().take(2);
        let mut words = near.flat_map(|line| line.split_whitespace());
        let found = words.find_map(|word| {
            let word = word.trim_matches(|c: char| "<>()[].,".contains(c));
            fits(word).then(|| word.to_owned())
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

fn is_signed(letter: &Letter) -> bool {
    let proof = letter.proof.as_ref();
    proof.is_some_and(|proof| proof.dkim == Outcome::Pass)
}

fn words_of(pieces: &[Value], into: &mut String) {
    for piece in pieces {
        match piece {
            Value::Array(pieces) => words_of(pieces, into),
            Value::Object(fields) => {
                into.push_str(fields.get("text").and_then(Value::as_str).unwrap_or(""));
                for field in fields.values().filter(|field| !field.is_string()) {
                    words_of(std::slice::from_ref(field), into);
                }
                if fields.contains_key("kind") {
                    into.push('\n');
                }
            }
            _ => {}
        }
    }
}

pub fn way_out_shown(letter: &Letter, blocks: &[Value]) -> Option<WayOut> {
    let page = in_head(letter).or_else(|| {
        let mut words = String::new();
        words_of(blocks, &mut words);
        let link = in_text(&words).or_else(|| blocks.iter().find_map(in_drawn));
        link.map(by_hand)
    });
    or_by_mail(letter, page)
}

pub fn way_out(letter: &Letter) -> Result<Option<WayOut>> {
    Ok(or_by_mail(letter, page_out(letter)?))
}

fn or_by_mail(letter: &Letter, page: Option<WayOut>) -> Option<WayOut> {
    if page.as_ref().is_some_and(|way| way.at_once) || !is_signed(letter) {
        return page;
    }
    let by_mail = letter.mail_out.clone();
    let by_mail = by_mail.filter(|link| farewell::note(link).is_some());
    let by_mail = by_mail.map(|link| WayOut {
        link,
        at_once: true,
    });
    by_mail.or(page)
}

fn in_head(letter: &Letter) -> Option<WayOut> {
    let at_once = letter.leaves_at_once && is_signed(letter);
    let link = letter.way_out.clone();
    link.map(|link| WayOut { link, at_once })
}

const fn by_hand(link: String) -> WayOut {
    WayOut {
        link,
        at_once: false,
    }
}

pub fn page_out(letter: &Letter) -> Result<Option<WayOut>> {
    if let Some(way) = in_head(letter) {
        return Ok(Some(way));
    }
    let found = in_text(&letter.text);
    if found.is_some() || !says_so(&letter.text) {
        return Ok(found.map(by_hand));
    }
    let found = mailbox::drawn(&letter.head.id, drawn::ROOM, drawn::LONGEST_HTML)?;
    Ok(found.blocks.iter().find_map(in_drawn).map(by_hand))
}

pub fn known(person: &str, address: &str) -> Result<Option<WayOut>> {
    let held = Subscription::query()
        .filter(Subscription::PERSON.eq(person.to_owned()))
        .filter(Subscription::ADDRESS.eq(address.to_lowercase()))
        .first()?;
    Ok(held.map(|row| WayOut {
        link: row.link,
        at_once: row.at_once == Some(true),
    }))
}

pub fn note(person: &str, letter: &Letter) -> Result<()> {
    let Some(WayOut { link, at_once }) = way_out(letter)? else {
        return Ok(());
    };
    let address = letter.from.address.to_lowercase();
    let held = Subscription::query()
        .filter(Subscription::PERSON.eq(person.to_owned()))
        .filter(Subscription::ADDRESS.eq(address.clone()))
        .first()?;
    let name = people::shown(&letter.from.name, &address);
    let (message, at) = (&letter.head.id, letter.head.at);
    let Some(row) = held else {
        Subscription::insert(NewSubscription {
            person: person.to_owned(),
            name,
            address,
            link,
            last_at: at,
            recent: Recent(Vec::new()).with(message, at),
            at_once: Some(at_once),
        })?;
        return Ok(());
    };
    let recent = Recent::read(&row.recent).with(message, at);
    let next = if at > row.last_at {
        Subscription {
            name,
            link,
            last_at: at,
            recent,
            at_once: Some(at_once),
            ..row
        }
    } else {
        Subscription { recent, ..row }
    };
    next.update()?;
    Ok(())
}

pub fn all(person: &str) -> Result<Vec<SubscriptionRow>> {
    let blocks = filters::own(person)?;
    let mut rows = Subscription::query()
        .filter(Subscription::PERSON.eq(person.to_owned()))
        .all()?;
    rows.sort_by_key(|row| std::cmp::Reverse(row.last_at));
    rows.truncate(MOST);
    let farewells = farewell::of(person)?;
    let farewell = |address: &str| farewells.iter().find(|one| one.address == address);
    let shown = rows.into_iter().map(|row| SubscriptionRow {
        at_once: row.at_once == Some(true),
        left: farewell(&row.address).map_or_else(String::new, |one| one.state.clone()),
        ignored: farewell(&row.address).is_some_and(|one| one.is_ignored(row.last_at)),
        blocked: blocks
            .iter()
            .any(|one| filters::is_blocked(one, &row.address)),
        count: Recent::read(&row.recent).young().0.len() as u32,
        address: row.address,
        name: row.name,
        link: row.link,
        last_at: row.last_at,
    });
    Ok(shown.collect())
}

#[cfg(test)]
mod tests {
    use acloud::serde_json::json;

    use super::in_drawn;

    #[test]
    fn a_way_out_is_found_in_a_drawn_newsletter() {
        let words = |text: &str, link: &str| json!({"spans": [{"text": text, "link": link}]});
        let drawn = json!([
            words("Read more", "https://example.com/news"),
            {"rows": [[{"blocks": [words("Unsubscribe", "https://example.com/out")]}]]},
        ]);
        assert_eq!(in_drawn(&drawn).as_deref(), Some("https://example.com/out"));
        assert_eq!(
            in_drawn(&json!([words("Unsubscribe", "javascript:x")])),
            None
        );
    }
}
