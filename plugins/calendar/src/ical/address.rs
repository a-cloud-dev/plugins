const PRINCIPAL_MARKERS: [&str; 2] = ["/principals/users/", "principal:principals/users/"];

pub fn key_of(value: &str) -> Option<String> {
    let lower = value.trim().to_lowercase();
    if let Some(email) = lower.strip_prefix("mailto:") {
        return (!email.is_empty()).then(|| format!("mailto:{email}"));
    }
    PRINCIPAL_MARKERS.iter().find_map(|marker| {
        let (_, rest) = lower.split_once(marker)?;
        let name = rest.trim_end_matches('/');
        (!name.is_empty() && !name.contains('/')).then(|| format!("user:{name}"))
    })
}

pub fn plain(value: &str) -> String {
    let text = value.trim();
    if text
        .get(..7)
        .is_some_and(|head| head.eq_ignore_ascii_case("mailto:"))
    {
        return text[7..].to_owned();
    }
    match key_of(text)
        .as_deref()
        .and_then(|key| key.strip_prefix("user:"))
    {
        Some(name) if name.contains(['@', ':']) => principal(name),
        Some(name) => name.to_owned(),
        None => text.to_owned(),
    }
}

fn principal(name: &str) -> String {
    format!("{}{name}", PRINCIPAL_MARKERS[1])
}

pub fn full(plain: &str) -> String {
    let text = plain.trim();
    if key_of(text).is_some() || text.starts_with("principal:") {
        text.to_owned()
    } else if text.contains(['@', ':', '/']) {
        format!("mailto:{text}")
    } else {
        principal(text)
    }
}
