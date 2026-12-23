use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::document::{children, text_of};

const MOST_LINES: usize = 1200;
const MOST_WORDS: usize = 600;
const AROUND: usize = 2;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffPart {
    pub kind: String,
    pub text: String,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: String,
    pub parts: Vec<DiffPart>,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Same,
    Removed,
    Added,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Removed => "removed",
            Self::Added => "added",
        }
    }
}

fn steps<T: PartialEq + Clone>(old: &[T], new: &[T]) -> Vec<(Step, T)> {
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
            out.push((Step::Same, old[i].clone()));
            i += 1;
            j += 1;
        } else if table[(i + 1) * width + j] >= table[i * width + j + 1] {
            out.push((Step::Removed, old[i].clone()));
            i += 1;
        } else {
            out.push((Step::Added, new[j].clone()));
            j += 1;
        }
    }
    out.extend(old[i..].iter().map(|one| (Step::Removed, one.clone())));
    out.extend(new[j..].iter().map(|one| (Step::Added, one.clone())));
    out
}

fn whole(step: Step, text: &str) -> DiffLine {
    DiffLine {
        kind: step.name().to_owned(),
        parts: vec![DiffPart {
            kind: step.name().to_owned(),
            text: text.to_owned(),
        }],
    }
}

fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut last: Option<char> = None;
    for (at, letter) in text.char_indices() {
        let goes_on = last.is_none_or(|last| {
            last.is_whitespace() || (last.is_alphanumeric() && letter.is_alphanumeric())
        });
        if !goes_on {
            out.push(&text[start..at]);
            start = at;
        }
        last = Some(letter);
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

fn within(old: &str, new: &str) -> Option<DiffLine> {
    let before = tokens(old);
    let after = tokens(new);
    if before.len().max(after.len()) > MOST_WORDS {
        return None;
    }
    let found = steps(&before, &after);
    let kept = found.iter().filter(|(step, _)| *step == Step::Same).count();
    if kept * 3 < before.len().min(after.len()).max(1) {
        return None;
    }
    let mut parts: Vec<DiffPart> = Vec::new();
    for (step, word) in found {
        match parts.last_mut() {
            Some(last) if last.kind == step.name() => last.text.push_str(word),
            _ => parts.push(DiffPart {
                kind: step.name().to_owned(),
                text: word.to_owned(),
            }),
        }
    }
    Some(DiffLine {
        kind: "changed".to_owned(),
        parts,
    })
}

fn close(removed: &mut Vec<String>, added: &mut Vec<String>, out: &mut Vec<DiffLine>) {
    let pairs = removed.len().min(added.len());
    for (old, new) in removed.iter().zip(added.iter()) {
        match within(old, new) {
            Some(line) => out.push(line),
            None => out.extend([whole(Step::Removed, old), whole(Step::Added, new)]),
        }
    }
    let left = removed[pairs..].iter().map(|text| (Step::Removed, text));
    let new = added[pairs..].iter().map(|text| (Step::Added, text));
    out.extend(left.chain(new).map(|(step, text)| whole(step, text)));
    removed.clear();
    added.clear();
}

fn folded(lines: &[DiffLine]) -> Vec<DiffLine> {
    let near = |at: usize| {
        let from = at.saturating_sub(AROUND);
        let to = (at + AROUND + 1).min(lines.len());
        lines[from..to].iter().any(|line| line.kind != "same")
    };
    let mut out: Vec<DiffLine> = Vec::new();
    let mut hidden = 0;
    for (at, line) in lines.iter().enumerate() {
        if !near(at) {
            hidden += 1;
            continue;
        }
        if hidden > 0 {
            out.push(skipped(hidden));
            hidden = 0;
        }
        out.push(line.clone());
    }
    if hidden > 0 && !out.is_empty() {
        out.push(skipped(hidden));
    }
    out
}

fn skipped(count: usize) -> DiffLine {
    DiffLine {
        kind: "skipped".to_owned(),
        parts: vec![DiffPart {
            kind: "skipped".to_owned(),
            text: count.to_string(),
        }],
    }
}

pub fn compare(old: &[String], new: &[String]) -> Vec<DiffLine> {
    let mut lines = Vec::new();
    let (mut removed, mut added) = (Vec::new(), Vec::new());
    for (step, text) in steps(old, new) {
        match step {
            _ if text.is_empty() => {}
            Step::Removed => removed.push(text),
            Step::Added => added.push(text),
            Step::Same => {
                close(&mut removed, &mut added, &mut lines);
                lines.push(whole(Step::Same, &text));
            }
        }
    }
    close(&mut removed, &mut added, &mut lines);
    folded(&lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(old: &[&str], new: &[&str]) -> Vec<String> {
        let owned = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
        let lines = compare(&owned(old), &owned(new));
        let sign = |part: &DiffPart| match part.kind.as_str() {
            "removed" => format!("[-{}]", part.text),
            "added" => format!("[+{}]", part.text),
            "skipped" => format!("..{}", part.text),
            _ => part.text.clone(),
        };
        lines
            .iter()
            .map(|line| line.parts.iter().map(sign).collect())
            .collect()
    }

    #[test]
    fn a_comparison_names_what_came_and_went() {
        let found = told(&["a", "b", "c"], &["a", "x", "c", "d"]);
        assert_eq!(found, ["a", "[-b]", "[+x]", "c", "[+d]"]);
    }

    #[test]
    fn a_changed_paragraph_shows_its_changed_words() {
        let found = told(&["Call on channel 12 today"], &["Call on channel 14 today"]);
        assert_eq!(found, ["Call on channel[- 12][+ 14] today"]);
        let found = told(
            &["Write down length and cargo"],
            &["Write down length, cargo"],
        );
        assert_eq!(found, ["Write down length[- and][+,] cargo"]);
    }

    #[test]
    fn long_unchanged_stretches_are_folded() {
        let old = ["1", "2", "3", "4", "5", "6", "7"];
        let new = ["1", "2", "3", "4", "5", "6", "8"];
        assert_eq!(told(&old, &new), ["..4", "5", "6", "[-7]", "[+8]"]);
        assert!(told(&old, &old).is_empty());
    }
}
