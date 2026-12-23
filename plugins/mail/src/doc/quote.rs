use crate::mailbox::{Contact, Letter};

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn after_tag<'a>(html: &'a str, lower: &str, name: &str) -> Option<&'a str> {
    let at = lower.find(&format!("<{name}"))?;
    let end = lower[at..].find('>')?;
    Some(&html[at + end + 1..])
}

fn without(html: &str, name: &str) -> String {
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let lower = rest.to_ascii_lowercase();
        let Some(at) = lower.find(&open) else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..at]);
        let Some(end) = lower[at..].find(&close) else {
            return out;
        };
        rest = &rest[at + end + close.len()..];
    }
}

pub fn body_of(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let inner = after_tag(html, &lower, "body").unwrap_or(html);
    let end = inner.to_ascii_lowercase().find("</body");
    let inner = end.map_or(inner, |end| &inner[..end]);
    ["script", "iframe", "object", "form", "title"]
        .iter()
        .fold(inner.to_owned(), |html, name| without(&html, name))
}

fn original(letter: &Letter) -> String {
    match &letter.html {
        Some(html) if !letter.cut => body_of(html),
        _ => {
            let lines: Vec<String> = letter.text.lines().map(escape).collect();
            lines.join("<br>")
        }
    }
}

pub fn quoted(letter: &Letter, introduction: &str) -> (String, String) {
    let lines = letter.text.lines().map(|line| match line.starts_with('>') {
        true => format!(">{line}"),
        false => format!("> {line}"),
    });
    let text = format!("{introduction}\n{}", lines.collect::<Vec<_>>().join("\n"));
    let html = format!(
        "<div>{}</div><blockquote style=\"margin:0 0 0 8px;border-left:1px solid #ccc;padding-left:8px\">{}</blockquote>",
        escape(introduction),
        original(letter)
    );
    (text, html)
}

fn named(people: &[Contact]) -> String {
    let all = people.iter().map(|one| match one.name.is_empty() {
        true => one.address.clone(),
        false => format!("{} <{}>", one.name, one.address),
    });
    all.collect::<Vec<_>>().join(", ")
}

pub fn forwarded(letter: &Letter, title: &str, names: [&str; 5], date: &str) -> (String, String) {
    let from = named(std::slice::from_ref(&letter.from));
    let (to, cc) = (named(&letter.to), named(&letter.cc));
    let values = [&from, date, &letter.head.subject, &to, &cc];
    let rows = names
        .iter()
        .zip(values)
        .filter(|(_, value)| !value.is_empty());
    let rows: Vec<String> = rows
        .map(|(name, value)| format!("{name}: {value}"))
        .collect();
    let start = format!("---------- {title} ----------");
    let text = format!("{start}\n{}\n\n{}", rows.join("\n"), letter.text);
    let head: Vec<String> = rows.iter().map(|row| escape(row)).collect();
    let html = format!(
        "<div>{start}<br>{}</div><br>{}",
        head.join("<br>"),
        original(letter)
    );
    (text, html)
}
