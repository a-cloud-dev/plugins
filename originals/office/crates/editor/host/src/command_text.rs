fn entries(inner: &str) -> Vec<&str> {
    let (mut parts, mut start, mut depth, mut quoted) = (Vec::new(), 0, 0i32, false);
    for (i, ch) in inner.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '{' | '[' | '(' if !quoted => depth += 1,
            '}' | ']' | ')' if !quoted => depth -= 1,
            ';' if !quoted && depth == 0 => {
                parts.push(inner.get(start..i).unwrap_or_default().trim());
                return parts;
            }
            ',' if !quoted && depth == 0 => {
                parts.push(inner.get(start..i).unwrap_or_default().trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(inner.get(start..).unwrap_or_default().trim());
    parts
}

fn described(entry: &str) -> Option<String> {
    let end = entry.find(|c: char| !c.is_alphanumeric())?;
    let name = entry.get(..end).filter(|n| !n.is_empty())?;
    let rest = entry.get(end..).unwrap_or_default();
    let (optional, rest) = match rest.strip_prefix('?') {
        Some(tail) => ("?", tail),
        None => ("", rest),
    };
    if !rest.is_empty() && !rest.starts_with(':') {
        return None;
    }
    let kind = rest.strip_prefix(':').map_or("value", str::trim);
    Some(format!("\"{name}\"{optional}: {}", kind.replace('"', "'")))
}

pub(crate) fn params_text(raw: &str) -> String {
    let Some(open) = raw.find('{') else {
        return raw.replace('"', "'");
    };
    let mut depth = 0i32;
    let close = raw.get(open..).and_then(|tail| {
        tail.char_indices().find_map(|(i, c)| {
            depth += i32::from(c == '{') - i32::from(c == '}');
            (depth == 0).then_some(open + i)
        })
    });
    let Some(close) = close else {
        return raw.replace('"', "'");
    };
    let inner = raw.get(open + 1..close).unwrap_or_default();
    let keys: Vec<String> = entries(inner).into_iter().filter_map(described).collect();
    format!("{{{}}}", keys.join(", "))
}

pub(crate) fn location_of(menu: &[&str]) -> String {
    match menu {
        [only] => format!("{only} › {only}"),
        many => many.join(" › "),
    }
}

pub(crate) fn portable_shortcut(shortcut: &str) -> String {
    shortcut.replace("Cmd+", "Mod+")
}
