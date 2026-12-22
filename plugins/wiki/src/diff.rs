use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::document::{children, text_of};

const MOST_LINES: usize = 1200;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: String,
    pub text: String,
}

pub fn lines(doc: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for block in children(doc) {
        push(block, &mut out);
    }
    out.truncate(MOST_LINES);
    out
}

fn push(node: &Value, out: &mut Vec<String>) {
    match node["type"].as_str().unwrap_or_default() {
        "table" | "panel" | "expand" => {
            for child in children(node) {
                push(child, out);
            }
        }
        "tableRow" => {
            let cells: Vec<String> = children(node).iter().map(text_of).collect();
            out.push(cells.join(" | "));
        }
        "codeBlock" => {
            let code: String = children(node)
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect();
            out.extend(code.lines().map(str::to_owned));
        }
        "toc" => {}
        _ => out.push(text_of(node)),
    }
}

fn line(kind: &str, text: &str) -> DiffLine {
    DiffLine {
        kind: kind.to_owned(),
        text: text.to_owned(),
    }
}

pub fn compare(old: &[String], new: &[String]) -> Vec<DiffLine> {
    let width = new.len() + 1;
    let mut table = vec![0u16; (old.len() + 1) * width];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            table[i * width + j] = if old[i] == new[j] {
                table[(i + 1) * width + j + 1] + 1
            } else {
                table[(i + 1) * width + j].max(table[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < old.len() && j < new.len() {
        if old[i] == new[j] {
            out.push(line("same", &old[i]));
            i += 1;
            j += 1;
        } else if table[(i + 1) * width + j] >= table[i * width + j + 1] {
            out.push(line("removed", &old[i]));
            i += 1;
        } else {
            out.push(line("added", &new[j]));
            j += 1;
        }
    }
    out.extend(old[i..].iter().map(|text| line("removed", text)));
    out.extend(new[j..].iter().map(|text| line("added", text)));
    out.retain(|one| !one.text.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comparison_names_what_came_and_went() {
        let old = ["a", "b", "c"].map(str::to_owned);
        let new = ["a", "x", "c", "d"].map(str::to_owned);
        let found = compare(&old, &new);
        let kinds: Vec<&str> = found.iter().map(|one| one.kind.as_str()).collect();
        assert_eq!(kinds, ["same", "removed", "added", "same", "added"]);
    }
}
