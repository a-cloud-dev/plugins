use std::collections::BTreeMap;

use super::fields::{Address, Fields, Labeled};
use super::line::{Prop, unescape};
use super::node::Node;

pub const STAR: &str = "starred";
pub const CUSTOM: &str = "X-ACLOUD-FIELD";
pub const DATES: [&str; 2] = ["X-ABDATE", "ANNIVERSARY"];
pub const RELATIONS: [&str; 2] = ["X-ABRELATEDNAMES", "RELATED"];
pub const PHONETIC_GIVEN: &str = "X-PHONETIC-FIRST-NAME";
pub const PHONETIC_FAMILY: &str = "X-PHONETIC-LAST-NAME";
pub const FILE_AS: &str = "SORT-STRING";
pub const LABEL: &str = "X-ABLABEL";
const WRAPPED: (&str, &str) = ("_$!<", ">!$_");
const NEUTRAL: [&str; 6] = ["pref", "internet", "voice", "text", "uri", "x-pref"];

pub type Groups = BTreeMap<String, String>;

pub fn base_name(prop: &Prop) -> &str {
    prop.name.rsplit('.').next().unwrap_or(&prop.name)
}

pub fn props<'a>(node: &'a Node, name: &'a str) -> impl Iterator<Item = &'a Prop> {
    node.props().filter(move |prop| base_name(prop) == name)
}

pub fn split(value: &str, separator: char) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut escaped = false;
    for character in value.chars() {
        let last = parts.len() - 1;
        if escaped {
            parts[last].push('\\');
            parts[last].push(character);
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if character == separator {
            parts.push(String::new());
        } else {
            parts[last].push(character);
        }
    }
    parts.iter().map(|part| unescape(part)).collect()
}

pub fn group_of(prop: &Prop) -> Option<String> {
    let (group, _) = prop.name.rsplit_once('.')?;
    Some(group.to_ascii_lowercase())
}

fn unwrapped(raw: &str) -> String {
    raw.strip_prefix(WRAPPED.0)
        .and_then(|rest| rest.strip_suffix(WRAPPED.1))
        .map_or_else(|| raw.to_owned(), str::to_lowercase)
}

pub fn group_labels(node: &Node) -> Groups {
    props(node, LABEL)
        .filter_map(|prop| Some((group_of(prop)?, unwrapped(&unescape(&prop.value)))))
        .collect()
}

fn types(prop: &Prop) -> impl Iterator<Item = String> {
    prop.params
        .iter()
        .filter(|(key, _)| key == "TYPE")
        .flat_map(|(_, value)| value.trim_matches('"').split(','))
        .map(|part| part.trim().to_lowercase())
}

fn known(kind: String) -> String {
    match kind.as_str() {
        "cell" | "iphone" => "mobile".to_owned(),
        _ => kind,
    }
}

pub fn label_in(prop: &Prop, groups: &Groups) -> String {
    group_of(prop)
        .and_then(|group| groups.get(&group).cloned())
        .or_else(|| types(prop).find(|kind| !kind.is_empty() && !NEUTRAL.contains(&kind.as_str())))
        .map_or_else(|| "other".to_owned(), known)
}

fn plain(value: &str) -> String {
    let text = unescape(value);
    ["tel:", "mailto:", "urn:uuid:"]
        .iter()
        .find_map(|start| text.strip_prefix(start))
        .unwrap_or(&text)
        .to_owned()
}

pub fn labeled_in(prop: &Prop, groups: &Groups) -> Labeled {
    Labeled {
        label: label_in(prop, groups),
        value: plain(&prop.value),
    }
}

pub fn labeled(node: &Node, names: &[&str]) -> Vec<Labeled> {
    let groups = group_labels(node);
    node.props()
        .filter(|prop| names.contains(&base_name(prop)))
        .map(|prop| labeled_in(prop, &groups))
        .collect()
}

pub fn address_in(prop: &Prop, groups: &Groups) -> Address {
    let mut parts = split(&prop.value, ';').into_iter();
    let mut next = || parts.next().unwrap_or_default();
    let (post_box, extended) = (next(), next());
    Address {
        label: label_in(prop, groups),
        extended: format!("{post_box} {extended}").trim().to_owned(),
        street: next(),
        city: next(),
        region: next(),
        code: next(),
        country: next(),
    }
}

pub fn addresses(node: &Node) -> Vec<Address> {
    let groups = group_labels(node);
    props(node, "ADR")
        .map(|prop| address_in(prop, &groups))
        .collect()
}

pub fn day(value: &str) -> String {
    let value = value.trim();
    let date = value.split(['T', ' ']).next().unwrap_or(value);
    let digits: String = date.chars().filter(char::is_ascii_digit).collect();
    match (date.starts_with("--"), digits.len()) {
        (true, 4) => format!("--{}-{}", &digits[..2], &digits[2..]),
        (false, 8) if date.is_ascii() => {
            format!("{}-{}-{}", &digits[..4], &digits[4..6], &digits[6..])
        }
        _ => value.to_owned(),
    }
}

pub fn day_in(prop: &Prop) -> String {
    let found = day(&prop.value);
    let omitted = prop.param("X-APPLE-OMIT-YEAR").unwrap_or("1604");
    match found.strip_prefix(omitted) {
        Some(rest) if rest.starts_with('-') => format!("-{rest}"),
        _ => found,
    }
}

pub fn date_in(prop: &Prop, groups: &Groups) -> Labeled {
    let label = match base_name(prop) {
        "ANNIVERSARY" => "anniversary".to_owned(),
        _ => label_in(prop, groups),
    };
    Labeled::new(label, day_in(prop))
}

pub fn dates(node: &Node) -> Vec<Labeled> {
    let groups = group_labels(node);
    node.props()
        .filter(|prop| DATES.contains(&base_name(prop)))
        .map(|prop| date_in(prop, &groups))
        .collect()
}

pub fn first_text(node: &Node, name: &str) -> String {
    props(node, name)
        .next()
        .map(|prop| unescape(&prop.value))
        .unwrap_or_default()
}

pub fn is_private(node: &Node) -> bool {
    let class = first_text(node, "CLASS").to_uppercase();
    ["PRIVATE", "CONFIDENTIAL"].contains(&class.as_str())
}

pub fn categories(node: &Node) -> (Vec<String>, bool) {
    let mut names: Vec<String> = Vec::new();
    let mut starred = false;
    for name in props(node, "CATEGORIES").flat_map(|prop| split(&prop.value, ',')) {
        let name = name.trim();
        if name.eq_ignore_ascii_case(STAR) {
            starred = true;
        } else if !name.is_empty() && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    (names, starred)
}

pub fn parts(node: &Node, name: &str) -> impl FnMut() -> String + use<> {
    let found = props(node, name)
        .next()
        .map(|prop| split(&prop.value, ';'))
        .unwrap_or_default();
    let mut found = found.into_iter();
    move || found.next().unwrap_or_default()
}

pub fn fields(node: &Node) -> Fields {
    let mut name = parts(node, "N");
    let (family, given, middle, prefix, suffix) = (name(), name(), name(), name(), name());
    let mut company = parts(node, "ORG");
    let (labels, starred) = categories(node);
    let mut found = Fields {
        name: first_text(node, "FN"),
        prefix,
        given,
        middle,
        family,
        suffix,
        phonetic_given: first_text(node, PHONETIC_GIVEN),
        phonetic_family: first_text(node, PHONETIC_FAMILY),
        nickname: first_text(node, "NICKNAME"),
        file_as: first_text(node, FILE_AS),
        company: company(),
        department: company(),
        job: first_text(node, "TITLE"),
        emails: labeled(node, &["EMAIL"]),
        phones: labeled(node, &["TEL"]),
        addresses: addresses(node),
        sites: labeled(node, &["URL"]),
        chats: labeled(node, &["IMPP"]),
        birthday: props(node, "BDAY").next().map(day_in).unwrap_or_default(),
        dates: dates(node),
        relations: labeled(node, &RELATIONS),
        custom: labeled(node, &[CUSTOM]),
        notes: first_text(node, "NOTE"),
        labels,
        starred,
    };
    if super::composed(&found).is_empty() && !is_company_only(&found) {
        (found.given, found.family) = super::names::split(&found.name);
    }
    found
}

fn is_company_only(fields: &Fields) -> bool {
    let name = fields.name.trim();
    let reached = fields.emails.iter().chain(&fields.phones);
    name == fields.company.trim()
        || name == fields.nickname.trim()
        || reached.into_iter().any(|entry| entry.value == name)
}
