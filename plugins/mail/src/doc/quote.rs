use acloud::serde_json::{Value, json};

use super::{list, read};
use crate::mailbox::{Contact, Letter};

fn named(people: &[Contact]) -> String {
    let all = people.iter().map(|one| match one.name.is_empty() {
        true => one.address.clone(),
        false => format!("{} <{}>", one.name, one.address),
    });
    all.collect::<Vec<_>>().join(", ")
}

pub fn forwarding(body: &Value, letter: &Letter, title: &str, names: [&str; 3]) -> Value {
    let values = [
        letter.head.subject.clone(),
        named(&letter.to),
        named(&letter.cc),
    ];
    let rows = names
        .iter()
        .zip(values)
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("{name}: {value}"));
    let mut lines = vec![format!("---------- {title} ----------")];
    lines.extend(rows);
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut content = list(body, "content").to_vec();
    content.push(read::paragraph(&lines));
    json!({"type": "doc", "content": content})
}
