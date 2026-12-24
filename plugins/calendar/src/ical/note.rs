use super::tree::{Node, Prop, escape};

pub const NOTE: &str = "X-RESPONSE-COMMENT";
const LONGEST: usize = 500;

pub fn clean(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    line.replace('"', "'")
        .chars()
        .filter(|one| !one.is_control())
        .take(LONGEST)
        .collect()
}

pub fn of(prop: &Prop) -> String {
    match prop.param("PARTSTAT") {
        None | Some("NEEDS-ACTION") => String::new(),
        Some(_) => clean(prop.param(NOTE).unwrap_or_default()),
    }
}

pub fn noted(prop: Prop, note: &str) -> Prop {
    if note.is_empty() {
        prop.without_param(NOTE)
    } else {
        prop.with_param(NOTE, &super::write::quote(note))
    }
}

pub fn told(node: &Node, guest: &Prop) -> String {
    let said = node.text("COMMENT").map(|text| clean(&text));
    said.filter(|text| !text.is_empty())
        .unwrap_or_else(|| clean(guest.param(NOTE).unwrap_or_default()))
}

pub fn comment(note: &str) -> Prop {
    Prop::new("COMMENT", &[], &escape(note))
}

pub fn write(node: &mut Node, is_theirs: impl Fn(&Prop) -> bool, note: &str) -> bool {
    let mut is_new = false;
    node.map_props(|prop| {
        let differs = prop.name == "ATTENDEE" && is_theirs(prop) && of(prop) != note;
        is_new |= differs;
        differs.then(|| noted(prop.clone(), note))
    });
    is_new
}
