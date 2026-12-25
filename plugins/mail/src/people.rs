use acloud::prelude::*;

use crate::language::german;
use crate::mailbox::{self, Contact, Head, Identity};

pub struct Me {
    pub id: String,
    pub identities: Vec<Identity>,
}

impl Me {
    pub fn load() -> Result<Self> {
        Ok(Self {
            id: mailbox::person()?,
            identities: mailbox::identities()?,
        })
    }

    pub fn is(&self, address: &str) -> bool {
        self.identities
            .iter()
            .any(|one| one.address.eq_ignore_ascii_case(address))
    }
}

fn unquoted(name: &str) -> &str {
    name.trim().trim_matches(['"', '\''])
}

pub fn read(text: &str) -> Vec<Contact> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' | ';' | '\n' if !quoted && (c != ',' || part.contains('@')) => {
                parts.push(std::mem::take(&mut part));
                continue;
            }
            _ => {}
        }
        part.push(c);
    }
    parts.push(part);
    let read = parts.iter().filter_map(|part| {
        let part = part.trim();
        if part.is_empty() {
            return None;
        }
        let Some((name, rest)) = part.rsplit_once('<') else {
            return Some(Contact {
                name: String::new(),
                address: part.to_owned(),
            });
        };
        Some(Contact {
            name: unquoted(name).to_owned(),
            address: rest.trim_end_matches('>').trim().to_owned(),
        })
    });
    read.collect()
}

pub fn is_address(address: &str) -> bool {
    let Some((name, host)) = address.rsplit_once('@') else {
        return false;
    };
    let forbidden = |c: char| c.is_whitespace() || "<>,;\"".contains(c);
    !name.is_empty()
        && address.len() <= 254
        && !address.contains(forbidden)
        && host.split('.').all(|part| !part.is_empty())
}

pub fn shown(name: &str, address: &str) -> String {
    let name = unquoted(name.split('<').next().unwrap_or_default());
    if !name.is_empty() && !name.contains('@') {
        return name.to_owned();
    }
    let short = address.split('@').next().unwrap_or(address);
    if short.is_empty() { address } else { short }.to_owned()
}

pub fn sender(head: &Head) -> String {
    match shown(&head.sender, &head.address) {
        name if !name.trim().is_empty() => name,
        _ if german() => "Unbekannter Absender".to_owned(),
        _ => "Unknown sender".to_owned(),
    }
}

pub fn first(name: &str) -> String {
    let whole = name.split_once(',').map_or(name, |(_, given)| given.trim());
    let short = whole.split_whitespace().next().unwrap_or(name);
    short.to_owned()
}

pub fn receivers(head: &Head) -> Vec<String> {
    let all = read(&head.recipients).into_iter().chain(read(&head.copies));
    all.map(|one| shown(&one.name, &one.address)).collect()
}
