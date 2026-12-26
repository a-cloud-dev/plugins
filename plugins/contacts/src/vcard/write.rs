use acloud::prelude::*;

use super::fields::{Fields, Patch};
use super::line::{Prop, escape};
use super::node::Node;
use super::read::{self, props};
use super::{shown_name, sync};
use crate::dates;

fn set_text(node: &mut Node, name: &str, value: &str) {
    if read::first_text(node, name) == value {
        return;
    }
    if value.is_empty() {
        node.retain_props(|prop| read::base_name(prop) != name);
    } else {
        node.replace(Prop::new(name, &[], &escape(value)));
    }
}

fn set_parts(node: &mut Node, name: &str, wanted: &[&str]) {
    let existing = props(node, name).next().cloned();
    let mut parts = existing
        .as_ref()
        .map(|prop| read::split(&prop.value, ';'))
        .unwrap_or_default();
    parts.resize(parts.len().max(wanted.len()), String::new());
    let is_same = parts.iter().zip(wanted).all(|(old, new)| old == new);
    if is_same {
        return;
    }
    for (old, new) in parts.iter_mut().zip(wanted) {
        *old = (*new).to_owned();
    }
    if name != "N" && parts.iter().all(String::is_empty) {
        node.retain_props(|prop| read::base_name(prop) != name);
        return;
    }
    if name == "ORG" {
        while parts.len() > 1 && parts.last().is_some_and(String::is_empty) {
            parts.pop();
        }
    }
    let value = parts
        .iter()
        .map(|part| escape(part))
        .collect::<Vec<_>>()
        .join(";");
    node.replace(match existing {
        Some(prop) => prop.with_value(&value),
        None => Prop::new(name, &[], &value),
    });
}

fn set_categories(node: &mut Node, fields: &Fields) {
    if read::categories(node) == (fields.labels.clone(), fields.starred) {
        return;
    }
    node.retain_props(|prop| read::base_name(prop) != "CATEGORIES");
    let star = fields.starred.then_some(read::STAR);
    let names = fields.labels.iter().map(String::as_str).chain(star);
    let value = names.map(escape).collect::<Vec<_>>().join(",");
    if !value.is_empty() {
        node.push(Prop::new("CATEGORIES", &[], &value));
    }
}

pub fn day_prop(node: &Node, name: &str, day: &str) -> Prop {
    let is_older = read::first_text(node, "VERSION").starts_with('3');
    match day.strip_prefix("--").filter(|_| is_older) {
        Some(rest) => Prop::new(
            name,
            &[("X-APPLE-OMIT-YEAR", "1604")],
            &format!("1604-{rest}"),
        ),
        None => Prop::new(name, &[], day),
    }
}

fn set_birthday(node: &mut Node, day: &str) {
    let now = props(node, "BDAY").next().map(read::day_in);
    if now.unwrap_or_default() == day {
        return;
    }
    node.retain_props(|prop| read::base_name(prop) != "BDAY");
    if !day.is_empty() {
        node.push(day_prop(node, "BDAY", day));
    }
}

pub fn complete(node: &mut Node) -> Result<()> {
    if read::first_text(node, "FN").trim().is_empty() {
        let name = shown_name(&read::fields(node));
        if name.is_empty() {
            return Err(Error::invalid("a contact needs a name"));
        }
        node.replace(Prop::new("FN", &[], &escape(&name)));
    }
    Ok(())
}

fn normal_dates(fields: &mut Fields) -> Result<()> {
    if !fields.birthday.is_empty() {
        fields.birthday = dates::normal(&fields.birthday)?;
    }
    for entry in &mut fields.dates {
        entry.value = dates::normal(&entry.value)?;
    }
    Ok(())
}

fn name_parts(fields: &Fields) -> [&str; 5] {
    [
        &fields.family,
        &fields.given,
        &fields.middle,
        &fields.prefix,
        &fields.suffix,
    ]
}

pub fn apply(node: &mut Node, patch: Patch, now: Timestamp) -> Result<()> {
    let before = read::fields(node);
    let touches_dates = patch.birthday.is_some() || patch.dates.is_some();
    patch.fresh(&before).tidy().check()?;
    let mut fields = patch.onto(before.clone()).tidy();
    if touches_dates {
        normal_dates(&mut fields)?;
    }
    let is_renamed = name_parts(&fields) != name_parts(&before);
    if is_renamed || shown_name(&before) == before.name {
        if is_renamed {
            fields.name.clear();
        }
        fields.name = shown_name(&fields);
    }
    if fields.name.trim().is_empty() {
        fields.name = shown_name(&fields);
    }
    if fields.name.is_empty() {
        return Err(Error::invalid("a contact needs a name"));
    }
    if is_renamed {
        set_parts(node, "N", &name_parts(&fields));
    }
    set_text(node, "FN", &fields.name);
    set_text(node, read::PHONETIC_GIVEN, &fields.phonetic_given);
    set_text(node, read::PHONETIC_FAMILY, &fields.phonetic_family);
    set_text(node, "NICKNAME", &fields.nickname);
    set_text(node, read::FILE_AS, &fields.file_as);
    set_parts(node, "ORG", &[&fields.company, &fields.department]);
    set_text(node, "TITLE", &fields.job);
    set_text(node, "NOTE", &fields.notes);
    sync::values(node, &["EMAIL"], &fields.emails);
    sync::values(node, &["TEL"], &fields.phones);
    sync::values(node, &["URL"], &fields.sites);
    sync::values(node, &["IMPP"], &fields.chats);
    sync::values(node, &read::RELATIONS, &fields.relations);
    sync::values(node, &[read::CUSTOM], &fields.custom);
    sync::addresses(node, &fields.addresses);
    sync::dates(node, &fields.dates);
    set_categories(node, &fields);
    set_birthday(node, &fields.birthday);
    node.replace(Prop::new("REV", &[], &dates::stamp(now)));
    Ok(())
}

pub fn new_card(uid: &str, mut fields: Fields, now: Timestamp) -> Result<Node> {
    let mut node = Node::new("VCARD");
    node.push(Prop::new("VERSION", &[], "3.0"));
    node.push(Prop::new("UID", &[], &escape(uid)));
    node.push(Prop::new("N", &[], ";;;;"));
    if super::composed(&fields).is_empty() && !fields.name.trim().is_empty() {
        (fields.given, fields.family) = super::names::split(&fields.name);
    }
    apply(&mut node, fields.into(), now)?;
    Ok(node)
}

pub fn set_uid(node: &mut Node, uid: &str) {
    node.replace(Prop::new("UID", &[], &escape(uid)));
}

pub fn label(node: &mut Node, labels: Vec<String>) {
    let fields = Fields {
        labels,
        ..read::fields(node)
    };
    set_categories(node, &fields);
}
