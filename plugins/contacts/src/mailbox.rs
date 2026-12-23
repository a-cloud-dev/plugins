use std::collections::BTreeMap;

use acloud::ErrorKind;
use acloud::mail::{self, Purpose, Query, Thread};
use acloud::prelude::*;

const PER_CALL: u32 = 100;
const MOST_CALLS: usize = 5;
const MOST_LETTERS: u32 = 5;
const MOST_ADDRESSES: usize = 3;
const MOST_READ: usize = 3;

pub struct Contacted {
    pub address: String,
    pub name: String,
    pub count: u64,
    pub last: Timestamp,
}

#[acloud::data]
pub struct Letter {
    pub id: String,
    pub subject: String,
    pub sender: String,
    pub preview: String,
    pub at: Timestamp,
}

fn if_allowed<T>(found: Result<T>) -> Result<Option<T>> {
    match found {
        Err(error) if matches!(error.kind(), ErrorKind::Denied | ErrorKind::NotFound) => Ok(None),
        other => other.map(Some),
    }
}

fn sent() -> Result<Vec<Thread>> {
    let query = Query::in_mailbox(mail::mailbox(Purpose::Sent)?.id);
    let mut found = Vec::new();
    let mut after: Option<String> = None;
    for _ in 0..MOST_CALLS {
        let page = mail::threads(&query, after.as_deref(), PER_CALL)?;
        found.extend(page.items);
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    Ok(found)
}

pub fn recipients(list: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut words: Vec<&str> = Vec::new();
    for part in list.split(", ") {
        words.push(part);
        if !part.contains('@') {
            continue;
        }
        let whole = std::mem::take(&mut words).join(", ");
        let (name, address) = whole
            .strip_suffix('>')
            .and_then(|whole| whole.rsplit_once('<'))
            .unwrap_or(("", whole.as_str()));
        let address = address.trim().to_lowercase();
        if address.contains('@') && !address.contains(' ') {
            found.push((name.trim().trim_matches('"').to_owned(), address));
        }
    }
    found
}

fn counted(threads: Vec<Thread>, own: &[String]) -> Vec<Contacted> {
    let mut people: BTreeMap<String, Contacted> = BTreeMap::new();
    for thread in threads.into_iter().filter(|thread| !thread.draft) {
        for (name, address) in recipients(&thread.recipients) {
            if own.contains(&address) {
                continue;
            }
            let known = people.entry(address.clone()).or_insert(Contacted {
                address,
                name: String::new(),
                count: 0,
                last: thread.at,
            });
            known.count += thread.messages.max(1);
            known.last = known.last.max(thread.at);
            if known.name.is_empty() {
                known.name = name;
            }
        }
    }
    let mut people: Vec<Contacted> = people.into_values().collect();
    people.sort_by(|a, b| (b.count, b.last, &a.address).cmp(&(a.count, a.last, &b.address)));
    people
}

pub fn contacted() -> Result<Option<Vec<Contacted>>> {
    if_allowed((|| {
        let own: Vec<String> = mail::identities()?
            .into_iter()
            .map(|one| one.address.to_lowercase())
            .collect();
        Ok(counted(sent()?, &own))
    })())
}

pub fn written_by(addresses: &[String], letters: &[Letter]) -> Result<Vec<String>> {
    let threads: Vec<String> = letters.iter().map(|letter| letter.id.clone()).collect();
    if threads.is_empty() {
        return Ok(Vec::new());
    }
    let mut own = if_allowed(mail::headers(&threads))?.unwrap_or_default();
    own.retain(|one| {
        let is_from = |address: &String| address.eq_ignore_ascii_case(&one.sender_address);
        !one.draft && addresses.iter().any(is_from)
    });
    own.sort_by_key(|one| std::cmp::Reverse(one.at));
    let ids: Vec<String> = own.into_iter().take(MOST_READ).map(|one| one.id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let found = if_allowed(mail::messages(&ids))?.unwrap_or_default();
    Ok(found.into_iter().map(|one| one.text).collect())
}

pub fn letters(addresses: &[String]) -> Result<Vec<Letter>> {
    let mut found: BTreeMap<String, Letter> = BTreeMap::new();
    for address in addresses.iter().take(MOST_ADDRESSES) {
        let query = Query {
            text: address.clone(),
            ..Query::default()
        };
        let page = if_allowed(mail::threads(&query, None, MOST_LETTERS))?;
        for thread in page.map(|page| page.items).unwrap_or_default() {
            found.insert(
                thread.id.clone(),
                Letter {
                    id: thread.id,
                    subject: thread.subject,
                    sender: thread.sender,
                    preview: thread.preview,
                    at: thread.at,
                },
            );
        }
    }
    let mut found: Vec<Letter> = found.into_values().collect();
    found.sort_by_key(|letter| std::cmp::Reverse(letter.at));
    found.truncate(usize::try_from(MOST_LETTERS)?);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::recipients;

    #[test]
    fn recipients_are_read_with_commas_in_names() {
        let found = recipients(
            "Berg, Ada <Ada@example.com>, tom@example.com, Nobody, \"Li\" <li@example.com>",
        );
        let addresses: Vec<&str> = found.iter().map(|one| one.1.as_str()).collect();
        assert_eq!(
            addresses,
            ["ada@example.com", "tom@example.com", "li@example.com"]
        );
        assert_eq!(found[0].0, "Berg, Ada");
        assert!(recipients("undisclosed-recipients").is_empty());
    }
}
