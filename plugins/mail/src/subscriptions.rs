use acloud::prelude::*;

use crate::filters;
use crate::mailbox::Letter;
use crate::people;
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

fn in_html(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    for (at, _) in lower.match_indices("<a ") {
        let end = lower[at..].find("</a>").map_or(lower.len(), |end| at + end);
        let link = &lower[at..end];
        if !WORDS.iter().any(|word| link.contains(word)) {
            continue;
        }
        let Some(start) = link.find("href=\"").map(|start| at + start + 6) else {
            continue;
        };
        let Some(close) = html[start..].find('"') else {
            continue;
        };
        let to = html[start..start + close].replace("&amp;", "&");
        if fits(&to) {
            return Some(to);
        }
    }
    None
}

fn in_text(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let says = |line: &str| {
        let line = line.to_lowercase();
        WORDS.iter().any(|word| line.contains(word))
    };
    for (at, line) in lines.iter().enumerate().rev() {
        if !says(line) {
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

pub fn way_out(letter: &Letter) -> Option<String> {
    let html = letter.html.as_deref().and_then(in_html);
    html.or_else(|| in_text(&letter.text))
}

pub fn note(person: &str, letter: &Letter) -> Result<()> {
    let Some(link) = way_out(letter) else {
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
    let shown = rows.into_iter().map(|row| SubscriptionRow {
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
