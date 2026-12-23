use super::fields::{Address, Labeled};
use super::line::{Prop, escape};
use super::node::Node;
use super::read::{self, Groups, base_name, group_labels, group_of};

fn is_type(label: &str) -> bool {
    !label.is_empty()
        && label
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn free_group(node: &Node) -> String {
    let used: Vec<String> = node.props().filter_map(group_of).collect();
    (1..)
        .map(|number| format!("item{number}"))
        .find(|name| !used.contains(name))
        .unwrap_or_default()
}

fn wrapped(label: &str) -> String {
    match label.to_lowercase().as_str() {
        "anniversary" => "_$!<Anniversary>!$_".to_owned(),
        "other" | "" => "_$!<Other>!$_".to_owned(),
        "spouse" => "_$!<Spouse>!$_".to_owned(),
        "partner" => "_$!<Partner>!$_".to_owned(),
        "child" => "_$!<Child>!$_".to_owned(),
        "mother" => "_$!<Mother>!$_".to_owned(),
        "father" => "_$!<Father>!$_".to_owned(),
        "friend" => "_$!<Friend>!$_".to_owned(),
        "manager" => "_$!<Manager>!$_".to_owned(),
        "assistant" => "_$!<Assistant>!$_".to_owned(),
        _ => escape(label),
    }
}

fn push_grouped(node: &mut Node, mut prop: Prop, label: &str) {
    let group = free_group(node);
    prop.name = format!("{group}.{}", prop.name);
    node.push(prop);
    let label = wrapped(label);
    node.push(Prop::new(&format!("{group}.X-ABLabel"), &[], &label));
}

fn push(node: &mut Node, name: &str, value: &str, label: &str, grouped: bool) {
    if grouped {
        push_grouped(node, Prop::new(name, &[], value), label);
        return;
    }
    let prop = Prop::new(name, &[], value);
    node.push(match label {
        "" | "other" => prop,
        "mobile" => prop.with_param("TYPE", "CELL"),
        _ => prop.with_param("TYPE", label),
    });
}

fn needs_group(label: &str) -> bool {
    !label.is_empty() && !is_type(label)
}

fn drop_lone_labels(node: &mut Node) {
    let used: Vec<String> = node
        .props()
        .filter(|prop| base_name(prop) != read::LABEL)
        .filter_map(group_of)
        .collect();
    node.retain_props(|prop| {
        base_name(prop) != read::LABEL || group_of(prop).is_some_and(|group| used.contains(&group))
    });
}

fn missing<T: PartialEq + Clone>(
    node: &mut Node,
    names: &[&str],
    wanted: &[T],
    read: fn(&Prop, &Groups) -> T,
) -> Vec<T> {
    let groups = group_labels(node);
    let mut left: Vec<T> = wanted.to_vec();
    let mut kept: Vec<Prop> = Vec::new();
    for prop in node.props().filter(|prop| names.contains(&base_name(prop))) {
        let found = read(prop, &groups);
        if let Some(at) = left.iter().position(|one| *one == found) {
            left.remove(at);
            kept.push(prop.clone());
        }
    }
    let comes_first = wanted.len() == left.len()
        || left
            .first()
            .is_none_or(|new| wanted.iter().position(|one| one == new) >= Some(kept.len()));
    if comes_first {
        node.retain_props(|prop| !names.contains(&base_name(prop)) || kept.contains(prop));
    } else {
        node.retain_props(|prop| !names.contains(&base_name(prop)));
        left = wanted.to_vec();
    }
    drop_lone_labels(node);
    left
}

pub fn values(node: &mut Node, names: &[&str], wanted: &[Labeled]) {
    if read::labeled(node, names) == wanted {
        return;
    }
    let always_grouped = [read::CUSTOM, read::RELATIONS[0]].contains(&names[0]);
    for entry in missing(node, names, wanted, read::labeled_in) {
        let value = match names[0] {
            "URL" | "IMPP" => entry.value.clone(),
            _ => escape(&entry.value),
        };
        let grouped = always_grouped || needs_group(&entry.label);
        push(node, names[0], &value, &entry.label, grouped);
    }
}

pub fn dates(node: &mut Node, wanted: &[Labeled]) {
    if read::dates(node) == wanted {
        return;
    }
    for entry in missing(node, &read::DATES, wanted, read::date_in) {
        let prop = super::write::day_prop(node, read::DATES[0], &entry.value);
        push_grouped(node, prop, &entry.label);
    }
}

pub fn addresses(node: &mut Node, wanted: &[Address]) {
    if read::addresses(node) == wanted {
        return;
    }
    for entry in missing(node, &["ADR"], wanted, read::address_in) {
        let parts = [
            "",
            &entry.extended,
            &entry.street,
            &entry.city,
            &entry.region,
            &entry.code,
            &entry.country,
        ];
        let value = parts.map(escape).join(";");
        push(node, "ADR", &value, &entry.label, needs_group(&entry.label));
    }
}
