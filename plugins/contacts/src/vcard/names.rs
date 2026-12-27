use super::Fields;

fn joined<'a>(parts: impl IntoIterator<Item = &'a String>) -> String {
    let parts = parts.into_iter().map(|part| part.trim());
    parts
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn composed(fields: &Fields) -> String {
    joined([
        &fields.prefix,
        &fields.given,
        &fields.middle,
        &fields.family,
        &fields.suffix,
    ])
}

pub fn shown_name(fields: &Fields) -> String {
    let first = |list: &[super::Labeled]| list.first().map(|entry| entry.value.trim().to_owned());
    [
        composed(fields),
        fields.name.trim().to_owned(),
        fields.nickname.trim().to_owned(),
        fields.company.trim().to_owned(),
        first(&fields.emails).unwrap_or_default(),
        first(&fields.phones).unwrap_or_default(),
    ]
    .into_iter()
    .find(|name| !name.is_empty())
    .unwrap_or_default()
}

pub fn split(name: &str) -> (String, String) {
    let words: Vec<&str> = name.split_whitespace().collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => (rest.join(" "), (*last).to_owned()),
        Some((only, _)) => ((*only).to_owned(), String::new()),
        None => (String::new(), String::new()),
    }
}
