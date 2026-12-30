use std::net::IpAddr;

use super::keys::Key;
use super::tables::{Found, State};
use super::zones::Asked;
use crate::proof::spf::{self, Visitor};
use crate::proof::tags::Tags;
use crate::proof::{Names, Outcome, dmarc};

const LONGEST: usize = 1000;
pub const POLICY: &str = "v=DMARC1; p=none";

pub fn name_of(key: &str, domain: &str) -> String {
    format!("{key}._domainkey.{domain}")
}

pub fn value_of(key: &Key) -> String {
    format!("v=DKIM1; k=rsa; p={}", key.public)
}

fn is_spf(text: &str) -> bool {
    let first = text.split_ascii_whitespace().next();
    first.is_some_and(|first| first.eq_ignore_ascii_case("v=spf1"))
}

pub fn permitting(found: &str, host: &str) -> String {
    let mut terms = found.split_ascii_whitespace();
    let rest: Vec<&str> = match terms.next() {
        Some(_) => terms.collect(),
        None => vec!["~all"],
    };
    format!("v=spf1 a:{host} {}", rest.join(" "))
        .trim_end()
        .to_owned()
}

fn holds(text: &str, key: &Key) -> bool {
    let published = Tags::read(text).and_then(|tags| tags.get("p").map(str::to_owned));
    let published: String = published.unwrap_or_default().split_whitespace().collect();
    published == key.public
}

async fn key<N: Names>(names: &N, domain: &str, key: &Key) -> Option<State> {
    let texts = names.txt(&name_of(&key.name, domain)).await.ok()?;
    Some(match texts.as_slice() {
        [] => State::Missing,
        [text] if holds(text, key) => State::There,
        _ => State::Other,
    })
}

async fn permits<N: Names>(names: &N, asked: &Asked, ips: &[IpAddr]) -> Option<State> {
    let sender = format!("postmaster@{}", asked.domain);
    let mut state = State::Other;
    for ip in ips {
        let visitor = Visitor {
            ip: *ip,
            sender: &sender,
            helo: &asked.host,
        };
        match spf::check(names, &visitor, &asked.domain).await {
            Outcome::Pass => state = State::There,
            Outcome::Later => return None,
            _ => return Some(State::Other),
        }
    }
    Some(state)
}

pub async fn look<N: Names>(names: &N, asked: &Asked) -> Found {
    let mut found = asked.found.clone();
    found.keys = Vec::new();
    for one in &asked.keys {
        let before = asked.found.keys.iter().find(|(name, _)| *name == one.name);
        let before = before.map(|(_, state)| *state).unwrap_or_default();
        let state = key(names, &asked.domain, one).await.unwrap_or(before);
        found.keys.push((one.name.clone(), state));
    }
    let ips = names.addresses(&asked.host).await;
    if let Ok(ips) = &ips {
        found.host = match ips.is_empty() {
            true => State::Missing,
            false => State::There,
        };
    }
    if let Ok(texts) = names.txt(&asked.domain).await {
        let text = texts.into_iter().find(|text| is_spf(text));
        let text = text.unwrap_or_default();
        let text: String = text
            .chars()
            .filter(|c| (' '..='~').contains(c))
            .take(LONGEST)
            .collect();
        let state = match text.is_empty() {
            true => Some(State::Missing),
            false => permits(names, asked, &ips.unwrap_or_default()).await,
        };
        found.spf = state.unwrap_or(found.spf);
        found.spf_text = text;
    }
    if let Ok(rule) = dmarc::find(names, &asked.domain).await {
        found.dmarc = match rule {
            Some(_) => State::There,
            None => State::Missing,
        };
    }
    found
}
