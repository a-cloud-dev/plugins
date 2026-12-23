use std::collections::BTreeSet;

const MOST_NAME: usize = 80;

pub fn decoded(address: &str) -> String {
    let mut bytes = Vec::with_capacity(address.len());
    let raw = address.as_bytes();
    let mut at = 0;
    while at < raw.len() {
        let hex = (raw[at] == b'%')
            .then(|| address.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        bytes.push(hex.unwrap_or(raw[at]));
        at += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn encoded(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn joined(from: &str, address: &str) -> String {
    let address = address.split(['?', '#']).next().unwrap_or_default();
    let address = decoded(address);
    let mut parts: Vec<&str> = match from.rsplit_once('/') {
        Some((folder, _)) if !address.starts_with('/') => folder.split('/').collect(),
        _ => Vec::new(),
    };
    for part in address.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    parts.join("/")
}

pub fn stem(path: &str) -> &str {
    let ends = [".markdown", ".md", ".html", ".htm"];
    ends.iter()
        .find_map(|end| {
            let at = path.len().checked_sub(end.len())?;
            let tail = path.get(at..)?;
            tail.eq_ignore_ascii_case(end).then(|| &path[..at])
        })
        .unwrap_or(path)
}

pub fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn name_for(title: &str) -> String {
    let kept = |c: char| {
        let is_safe = !c.is_control() && !"\\/:*?\"<>|#%".contains(c);
        if is_safe { c } else { '_' }
    };
    let clean: String = title.chars().map(kept).take(MOST_NAME).collect();
    match clean.trim().trim_matches('.').trim() {
        "" => "_".to_owned(),
        name => name.to_owned(),
    }
}

pub fn free_name(wanted: String, taken: &mut BTreeSet<String>) -> String {
    let mut name = wanted.clone();
    let mut number = 2;
    while !taken.insert(name.to_lowercase()) {
        name = match wanted.rsplit_once('.').filter(|(_, end)| end.len() <= 5) {
            Some((start, end)) => format!("{start} {number}.{end}"),
            None => format!("{wanted} {number}"),
        };
        number += 1;
    }
    name
}

pub fn media_type(name: &str) -> &'static str {
    let end = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match end.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "log" => "text/plain",
        "csv" => "text/csv",
        "zip" => "application/zip",
        "mp4" => "video/mp4",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_followed_from_the_page_they_stand_on() {
        assert_eq!(joined("a/b/c.md", "../x%20y.md#z"), "a/x y.md");
        assert_eq!(joined("c.md", "files/1.png?w=2"), "files/1.png");
        assert_eq!(joined("a/b.md", "/top.md"), "top.md");
        assert_eq!(joined("a.md", "../../../x"), "x");
        assert_eq!(decoded(&encoded("ä b/ü%.md")), "ä b/ü%.md");
        assert_eq!(decoded("100%"), "100%");
    }

    #[test]
    fn names_are_safe_and_never_meet() {
        let mut taken = BTreeSet::new();
        let mut give = |title: &str| free_name(name_for(title), &mut taken);
        assert_eq!(give("A/B: c?"), "A_B_ c_");
        assert_eq!(give("plan"), "plan");
        assert_eq!(give("Plan"), "Plan 2");
        assert_eq!(give(".."), "_");
        assert_eq!(stem("a/b.HTML"), "a/b");
        assert_eq!(stem("ä.m"), "ä.m");
    }
}
