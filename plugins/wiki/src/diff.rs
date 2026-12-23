use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::document::{children, text_of};
use crate::looks::{self, Look, LookChange};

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
    pub looks: Vec<LookChange>,
}

#[derive(Clone, Debug, Default)]
pub struct Line {
    text: String,
    looks: Vec<Look>,
}

impl PartialEq for Line {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text && (!self.text.is_empty() || self.pictures().eq(other.pictures()))
    }
}

impl Line {
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            looks: Vec::new(),
        }
    }

    fn pictures(&self) -> impl Iterator<Item = &str> {
        self.looks.iter().filter_map(Look::picture)
    }

    fn is_blank(&self) -> bool {
        self.text.is_empty() && self.pictures().next().is_none()
    }
}

pub fn lines(doc: &Value) -> Vec<Line> {
    let mut out = Vec::new();
    for block in children(doc) {
        push(block, &mut out);
    }
    out.truncate(MOST_LINES);
    out
}

fn push(node: &Value, out: &mut Vec<Line>) {
    match node["type"].as_str().unwrap_or_default() {
        "panel" => {
            let from = out.len();
            for child in children(node) {
                push(child, out);
            }
            for line in &mut out[from..] {
                line.looks.push(Look::boxed(&node["attrs"]["kind"]));
            }
        }
        "table" | "expand" => {
            for child in children(node) {
                push(child, out);
            }
        }
        "tableRow" => {
            let cells: Vec<String> = children(node).iter().map(text_of).collect();
            out.push(Line {
                text: cells.join(" | "),
                looks: looks::of(node),
            });
        }
        "codeBlock" => {
            let code: String = children(node)
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect();
            out.extend(code.lines().map(Line::plain));
        }
        "toc" => {}
        _ => out.push(Line {
            text: text_of(node),
            looks: looks::of(node),
        }),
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

fn steps<T: PartialEq>(old: &[T], new: &[T]) -> Vec<(Step, usize)> {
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
            out.push((Step::Same, j));
            i += 1;
            j += 1;
        } else if table[(i + 1) * width + j] >= table[i * width + j + 1] {
            out.push((Step::Removed, i));
            i += 1;
        } else {
            out.push((Step::Added, j));
            j += 1;
        }
    }
    out.extend((i..old.len()).map(|at| (Step::Removed, at)));
    out.extend((j..new.len()).map(|at| (Step::Added, at)));
    out
}

fn whole(step: Step, line: &Line) -> DiffLine {
    let change = match step {
        Step::Same => None,
        Step::Removed => Some("lost"),
        Step::Added => Some("gained"),
    };
    DiffLine {
        kind: step.name().to_owned(),
        parts: vec![DiffPart {
            kind: step.name().to_owned(),
            text: line.text.clone(),
        }],
        looks: change.map_or_else(Vec::new, |change| looks::pictures(&line.looks, change)),
    }
}

fn restyled(old: &Line, new: &Line, mut line: DiffLine) -> DiffLine {
    line.looks = looks::changes((&old.text, &old.looks), (&new.text, &new.looks));
    if line.kind == "same" && !line.looks.is_empty() {
        line.kind = "changed".to_owned();
    }
    line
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
    for (step, at) in found {
        let word = if step == Step::Removed {
            before[at]
        } else {
            after[at]
        };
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
        looks: Vec::new(),
    })
}

fn close(removed: &mut Vec<&Line>, added: &mut Vec<&Line>, out: &mut Vec<DiffLine>) {
    let pairs = removed.len().min(added.len());
    for (old, new) in removed.iter().zip(added.iter()) {
        match within(&old.text, &new.text) {
            Some(line) => out.push(restyled(old, new, line)),
            None => out.extend([whole(Step::Removed, old), whole(Step::Added, new)]),
        }
    }
    let left = removed[pairs..].iter().map(|line| (Step::Removed, line));
    let new = added[pairs..].iter().map(|line| (Step::Added, line));
    out.extend(left.chain(new).map(|(step, line)| whole(step, line)));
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
        looks: Vec::new(),
    }
}

pub fn compare(old: &[Line], new: &[Line]) -> Vec<DiffLine> {
    let mut lines = Vec::new();
    let (mut removed, mut added) = (Vec::new(), Vec::new());
    let mut before = 0;
    for (step, at) in steps(old, new) {
        let line = if step == Step::Removed {
            &old[at]
        } else {
            &new[at]
        };
        let was = before;
        if step != Step::Added {
            before += 1;
        }
        match step {
            _ if line.is_blank() => {}
            Step::Removed => removed.push(line),
            Step::Added => added.push(line),
            Step::Same => {
                close(&mut removed, &mut added, &mut lines);
                lines.push(restyled(&old[was], line, whole(Step::Same, line)));
            }
        }
    }
    close(&mut removed, &mut added, &mut lines);
    folded(&lines)
}

#[cfg(test)]
mod tests {
    use acloud::serde_json::json;

    use super::*;

    fn told(old: &[&str], new: &[&str]) -> Vec<String> {
        let owned = |all: &[&str]| all.iter().map(|one| Line::plain(one)).collect::<Vec<_>>();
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
    fn a_changed_look_is_told_although_the_words_stay() {
        let paragraph = |content: Value| json!({"type": "doc", "content": [{"type": "paragraph", "content": content}]});
        let text = |text: &str, marks: Value| json!({"type": "text", "text": text, "marks": marks});
        let link = |to: &str| json!([{"type": "link", "attrs": {"href": to}}]);
        let told = |old: Value, new: Value| -> Vec<String> {
            let found = compare(&lines(&old), &lines(&new));
            let looks = found.iter().flat_map(|line| &line.looks);
            looks
                .map(|look| format!("{} {} {}", look.change, look.what, look.text))
                .collect()
        };
        let plain = paragraph(json!([text("Close the gate", json!([]))]));
        let bold = json!([{"type": "bold"}]);
        let strong = paragraph(json!([
            text("Close ", json!([])),
            text("the ", bold.clone()),
            text("gate", bold)
        ]));
        assert_eq!(
            told(plain.clone(), strong.clone()),
            ["gained bold the gate"]
        );
        assert_eq!(told(strong, plain.clone()), ["lost bold the gate"]);
        let (one, two) = (link("https://a.example"), link("https://b.example"));
        let (one, two) = (
            paragraph(json!([text("map", one)])),
            paragraph(json!([text("map", two)])),
        );
        assert_eq!(told(one, two), ["other link map"]);
        let mut heading = plain.clone();
        heading["content"][0]["type"] = json!("heading");
        heading["content"][0]["attrs"] = json!({"level": 2});
        assert_eq!(told(plain.clone(), heading), ["gained heading "]);
        let boxed = |kind: &str| json!({"type": "doc", "content": [{"type": "panel", "attrs": {"kind": kind}, "content": plain["content"]}]});
        assert_eq!(told(boxed("info"), boxed("warning")), ["other box "]);
        let picture = |source: &str| {
            paragraph(json!([{"type": "image", "attrs": {"src": source, "alt": "pier"}}]))
        };
        assert_eq!(
            told(picture("upload:a"), picture("upload:b")),
            ["lost image pier", "gained image pier"]
        );
        assert!(told(picture("upload:a"), picture("upload:a")).is_empty());
        assert!(told(plain.clone(), plain).is_empty());
    }

    #[test]
    fn long_unchanged_stretches_are_folded() {
        let old = ["1", "2", "3", "4", "5", "6", "7"];
        let new = ["1", "2", "3", "4", "5", "6", "8"];
        assert_eq!(told(&old, &new), ["..4", "5", "6", "[-7]", "[+8]"]);
        assert!(told(&old, &old).is_empty());
    }
}
