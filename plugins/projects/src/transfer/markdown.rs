use acloud::serde_json::{Value, json};

const DEEPEST: usize = 8;
const PAIRS: [(&str, &str); 4] = [
    ("**", "bold"),
    ("__", "bold"),
    ("~~", "strike"),
    ("*", "italic"),
];

fn plain(text: &str, marks: &[Value]) -> Option<Value> {
    (!text.is_empty()).then(|| match marks {
        [] => json!({"type": "text", "text": text}),
        marks => json!({"type": "text", "text": text, "marks": marks}),
    })
}

fn paired<'a>(rest: &'a str, sign: &str) -> Option<(&'a str, &'a str)> {
    let inner = rest.strip_prefix(sign)?;
    let end = inner.find(sign)?;
    let held = &inner[..end];
    let fits = !held.is_empty() && held.trim() == held;
    fits.then(|| (held, &inner[end + sign.len()..]))
}

fn link(rest: &str) -> Option<(&str, &str, &str)> {
    let rest = rest.strip_prefix('!').unwrap_or(rest).strip_prefix('[')?;
    let (label, rest) = rest.split_once("](")?;
    let (address, rest) = rest.split_once(')')?;
    let address = address.split_whitespace().next()?;
    let is_web = address.starts_with("https://") || address.starts_with("http://");
    let shown = if label.is_empty() { address } else { label };
    is_web.then_some((shown, address, rest))
}

fn marked(rest: &str, marks: &[Value], out: &mut Vec<Value>) -> Option<usize> {
    let with = |mark: Value| marks.iter().cloned().chain([mark]).collect::<Vec<_>>();
    if let Some((held, after)) = paired(rest, "`") {
        out.extend(plain(held, marks));
        return Some(rest.len() - after.len());
    }
    if let Some((label, address, after)) = link(rest) {
        let mark = json!({"type": "link", "attrs": {"href": address}});
        out.extend(plain(label, &with(mark)));
        return Some(rest.len() - after.len());
    }
    for (sign, name) in PAIRS {
        if let Some((held, after)) = paired(rest, sign) {
            let is_new = marks.iter().all(|mark| mark["type"] != name);
            let marks = if is_new {
                with(json!({"type": name}))
            } else {
                marks.to_vec()
            };
            spans(held, &marks, out);
            return Some(rest.len() - after.len());
        }
    }
    None
}

fn spans(text: &str, marks: &[Value], out: &mut Vec<Value>) {
    let mut start = 0;
    let mut at = 0;
    while let Some(sign) = text[at..].find(['*', '_', '~', '`', '[', '!']) {
        at += sign;
        let mut found = Vec::new();
        match marked(&text[at..], marks, &mut found) {
            Some(length) => {
                out.extend(plain(&text[start..at], marks));
                out.append(&mut found);
                at += length;
                start = at;
            }
            None => at += 1,
        }
    }
    out.extend(plain(&text[start..], marks));
}

fn block(kind: &str, attrs: &Value, text: &str) -> Value {
    let mut content = Vec::new();
    spans(text, &[], &mut content);
    json!({"type": kind, "attrs": attrs, "content": content})
}

fn heading(line: &str) -> Option<Value> {
    let level = line.chars().take_while(|c| *c == '#').count();
    let text = line[level..].strip_prefix(' ')?;
    let is_one = (1..=6).contains(&level);
    is_one.then(|| block("heading", &json!({"level": level}), text.trim()))
}

fn numbered(line: &str) -> Option<&str> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let is_one = (1..=3).contains(&digits);
    line[digits..].strip_prefix(". ").filter(|_| is_one)
}

fn item(line: &str) -> Option<Value> {
    let words = line.trim_start();
    let level = ((line.len() - words.len()) / 2).min(DEEPEST);
    let list = |kind: &str, format: &str, sign: &str| {
        let list =
            json!({"numId": null, "level": level, "kind": kind, "format": format, "text": sign});
        json!({"list": list})
    };
    if let Some(text) = numbered(words) {
        return Some(block("paragraph", &list("ordered", "decimal", "%1."), text));
    }
    let text = ["- ", "* ", "+ "]
        .iter()
        .find_map(|sign| words.strip_prefix(sign))?;
    let (sign, text) = match text.get(..4) {
        Some("[ ] ") => ("☐", &text[4..]),
        Some("[x] " | "[X] ") => ("☑", &text[4..]),
        _ => ("•", text),
    };
    Some(block("paragraph", &list("bullet", "bullet", sign), text))
}

fn code(language: &str, lines: &[&str]) -> Value {
    let is_name = |c: char| c.is_ascii_alphanumeric() || "_+#. -".contains(c);
    let language: String = language.chars().filter(|c| is_name(*c)).take(40).collect();
    let content: Vec<Value> = plain(&lines.join("\n"), &[]).into_iter().collect();
    json!({"type": "codeBlock", "attrs": {"language": language}, "content": content})
}

pub fn document(text: &str) -> Option<Value> {
    let mut blocks: Vec<Value> = Vec::new();
    let mut lines = text.lines();
    let mut is_apart = false;
    while let Some(line) = lines.next() {
        let words = line.trim();
        if words.is_empty() || (words.starts_with("<!--") && words.ends_with("-->")) {
            is_apart = !blocks.is_empty();
            continue;
        }
        if let Some(language) = words.strip_prefix("```") {
            let held: Vec<&str> = lines
                .by_ref()
                .take_while(|line| line.trim() != "```")
                .collect();
            blocks.push(code(language.trim(), &held));
        } else if let Some(found) = heading(words).or_else(|| item(line)) {
            blocks.push(found);
        } else {
            let follows = blocks.last().is_some_and(|last| last["attrs"].is_null());
            if is_apart && follows {
                blocks.push(json!({"type": "paragraph"}));
            }
            let mut content = Vec::new();
            spans(words, &[], &mut content);
            blocks.push(json!({"type": "paragraph", "content": content}));
        }
        is_apart = false;
    }
    (!blocks.is_empty()).then(|| json!({"type": "doc", "content": blocks}))
}

#[cfg(test)]
mod tests {
    use super::document;
    use acloud::serde_json::{Value, json};

    fn blocks(text: &str) -> Vec<Value> {
        document(text).unwrap()["content"]
            .as_array()
            .unwrap()
            .clone()
    }

    #[test]
    fn headings_lists_and_code_become_blocks() {
        let text = "## Steps\n\n1. Go\n- [x] Rope\n  - knot\n```rust\nlet a = 1;\n\nb();\n```\nOne\n\nTwo\n<!-- hidden -->";
        let found = blocks(text);
        let kinds: Vec<&str> = found.iter().map(|b| b["type"].as_str().unwrap()).collect();
        assert_eq!(
            kinds,
            [
                "heading",
                "paragraph",
                "paragraph",
                "paragraph",
                "codeBlock",
                "paragraph",
                "paragraph",
                "paragraph"
            ]
        );
        assert_eq!(found[1]["attrs"]["list"]["kind"], "ordered");
        assert_eq!(found[2]["attrs"]["list"]["text"], "☑");
        assert_eq!(found[3]["attrs"]["list"]["level"], 1);
        assert_eq!(found[4]["content"][0]["text"], "let a = 1;\n\nb();");
        assert_eq!(document(" \n"), None);
    }

    #[test]
    fn marks_and_links_are_kept_and_other_signs_stay() {
        let found =
            &blocks("Ä **bold *both*** and `a*b` [map](https://example.org/a) snake_case 2 * 3 *")
                [0]["content"];
        assert_eq!(
            found[1],
            json!({"type": "text", "text": "bold *both", "marks": [{"type": "bold"}]})
        );
        let link =
            json!({"type": "text", "text": "[x](javascript:alert) ![](https://example.org/p.png)"});
        let shown = &blocks(link["text"].as_str().unwrap())[0]["content"];
        assert_eq!(shown[0]["text"], "[x](javascript:alert) ");
        assert_eq!(
            shown[1]["marks"][0]["attrs"]["href"],
            "https://example.org/p.png"
        );
        assert_eq!(
            blocks("snake_case 2 * 3 * 4")[0]["content"][0]["text"],
            "snake_case 2 * 3 * 4"
        );
    }
}
