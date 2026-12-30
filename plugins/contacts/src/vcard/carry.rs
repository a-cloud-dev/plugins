use super::read::{self, base_name, labeled};
use super::{Node, first_text, sync};

const PRIVATE: &str = "CLASS";
const LABELS: &str = "CATEGORIES";
const WITHOUT_LABELS: [&str; 2] = ["apple", "iphone"];

fn has(node: &Node, name: &str) -> bool {
    read::props(node, name).next().is_some()
}

fn knows_labels(sent: &Node) -> bool {
    let program = first_text(sent, "PRODID").to_lowercase();
    !WITHOUT_LABELS.iter().any(|name| program.contains(name))
}

pub fn carry(sent: &mut Node, before: &Node) -> bool {
    let mut names = vec![PRIVATE];
    if !knows_labels(sent) {
        names.push(LABELS);
    }
    names.retain(|name| !has(sent, name));
    let lost: Vec<_> = before
        .props()
        .filter(|prop| names.contains(&base_name(prop)))
        .cloned()
        .collect();
    let own = if has(sent, read::CUSTOM) {
        Vec::new()
    } else {
        labeled(before, &[read::CUSTOM])
    };
    let is_changed = !lost.is_empty() || !own.is_empty();
    lost.into_iter().for_each(|prop| sent.push(prop));
    if !own.is_empty() {
        sync::values(sent, &[read::CUSTOM], &own);
    }
    is_changed
}
