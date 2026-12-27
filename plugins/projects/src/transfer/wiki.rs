const MARKS: [(char, &str); 3] = [('*', "**"), ('_', "*"), ('-', "~~")];

fn heading(line: &str) -> Option<String> {
    let level = line.strip_prefix('h')?.chars().next()?.to_digit(10)?;
    let text = line[2..].strip_prefix(". ")?;
    let signs = "#".repeat(level.clamp(1, 6) as usize);
    Some(format!("{signs} {text}"))
}

fn item(line: &str) -> Option<String> {
    let (signs, text) = line.split_once(' ')?;
    let is_list = !signs.is_empty() && signs.chars().all(|sign| "*#-".contains(sign));
    if !is_list || (signs.len() > 1 && signs.starts_with('-')) {
        return None;
    }
    let sign = if signs.ends_with('#') { "1." } else { "-" };
    let depth = "  ".repeat(signs.len() - 1);
    Some(format!("{depth}{sign} {}", words(text)))
}

fn link(rest: &str) -> Option<(String, usize)> {
    let end = rest.find(']')?;
    let held = &rest[1..end];
    let mut parts = held.split('|');
    let (first, second) = (parts.next()?, parts.next());
    let (label, address) = second.map_or((first, first), |address| (first, address));
    let is_web = address.starts_with("https://") || address.starts_with("http://");
    if let Some(person) = held.strip_prefix('~') {
        let name = person.strip_prefix("accountid:").unwrap_or(person);
        return Some((format!("@{name}"), end + 1));
    }
    is_web.then(|| (format!("[{label}]({address})"), end + 1))
}

fn mark(rest: &str, before: Option<char>) -> Option<(String, usize)> {
    let sign = rest.chars().next()?;
    let (_, other) = MARKS.iter().find(|(own, _)| *own == sign)?;
    let is_inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let inner = &rest[1..];
    let end = inner.find(sign)?;
    let held = &inner[..end];
    let fits = !held.is_empty() && held.trim() == held;
    let is_word = is_inside(before) || is_inside(inner[end + 1..].chars().next());
    (fits && !is_word).then(|| (format!("{other}{}{other}", words(held)), end + 2))
}

fn hidden(rest: &str) -> Option<(String, usize)> {
    let end = rest.find('}')?;
    let name = &rest[1..end];
    let is_dropped = ["color", "quote", "panel", "anchor"]
        .iter()
        .any(|known| name == *known || name.starts_with(&format!("{known}:")));
    if is_dropped {
        return Some((String::new(), end + 1));
    }
    let inner = rest.strip_prefix("{{")?;
    let end = inner.find("}}")?;
    Some((format!("`{}`", &inner[..end]), end + 4))
}

fn words(text: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(next) = text[at..].chars().next() {
        let rest = &text[at..];
        let found = match next {
            '{' => hidden(rest),
            '[' => link(rest),
            _ => mark(rest, text[..at].chars().next_back()),
        };
        if let Some((written, length)) = found {
            out.push_str(&written);
            at += length;
        } else {
            out.push(next);
            at += next.len_utf8();
        }
    }
    out
}

fn fence(line: &str) -> Option<(String, &'static str)> {
    let inner = line.strip_prefix('{')?.strip_suffix('}')?;
    if inner == "noformat" {
        return Some((String::new(), "{noformat}"));
    }
    let rest = inner.strip_prefix("code")?;
    let told = rest.strip_prefix(':').unwrap_or_default();
    let language = told.split('|').next().unwrap_or_default();
    let is_name = !language.contains('=');
    let language = if is_name { language } else { "" };
    Some((language.to_owned(), "{code}"))
}

fn apart(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let open = line.find("{code").or_else(|| line.find("{noformat"));
        let end = open.and_then(|at| line[at..].find('}').map(|end| at + end + 1));
        match (open, end) {
            (Some(at), Some(end)) if at > 0 || end < line.len() => {
                let close = if line[at..].starts_with("{code") {
                    "{code}"
                } else {
                    "{noformat}"
                };
                let rest = line[end..].replace(close, &format!("\n{close}\n"));
                out.push_str(&format!("{}\n{}\n{rest}\n", &line[..at], &line[at..end]));
            }
            _ => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

pub fn as_markdown(text: &str) -> String {
    let text = apart(text);
    let mut out: Vec<String> = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if let Some((language, close)) = fence(line) {
            out.push(format!("```{language}"));
            let held = lines.by_ref().take_while(|line| line.trim() != close);
            out.extend(held.map(str::to_owned));
            out.push("```".to_owned());
            continue;
        }
        let found = heading(line).or_else(|| item(line));
        out.push(found.unwrap_or_else(|| words(line)));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::as_markdown;

    #[test]
    fn the_markup_of_jira_becomes_markdown() {
        let text = "h2. Steps\n# Open *the* map\n## Zoom _in_\n* {{pier}} -old-\nSee [the plan|https://example.org/p] or [https://example.org]\n{code:java}\nint a = b*c*d;\n{code}\n{color:red}Red{color} [~accountid:7] snake_case_name 2-3-4";
        let wanted = "## Steps\n1. Open **the** map\n  1. Zoom *in*\n- `pier` ~~old~~\nSee [the plan](https://example.org/p) or [https://example.org](https://example.org)\n```java\nint a = b*c*d;\n```\nRed @7 snake_case_name 2-3-4";
        assert_eq!(as_markdown(text), wanted);
        assert_eq!(as_markdown("{code}a{code}").trim(), "```\na\n```");
        assert_eq!(as_markdown("[x] {odd ä *"), "[x] {odd ä *");
    }
}
