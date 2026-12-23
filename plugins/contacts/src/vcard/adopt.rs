use super::line::Prop;
use super::node::Node;
use super::read::base_name;

const OWN: [&str; 26] = [
    "VERSION",
    "PRODID",
    "UID",
    "REV",
    "N",
    "FN",
    "PHOTO",
    "NICKNAME",
    "ORG",
    "TITLE",
    "NOTE",
    "BDAY",
    "EMAIL",
    "TEL",
    "ADR",
    "URL",
    "IMPP",
    "CATEGORIES",
    "ANNIVERSARY",
    "X-ABDATE",
    "X-ABRELATEDNAMES",
    "RELATED",
    "X-ACLOUD-FIELD",
    "X-ABLABEL",
    "X-PHONETIC-FIRST-NAME",
    "X-PHONETIC-LAST-NAME",
];

pub fn adopt(node: &mut Node, other: &Node) {
    let foreign: Vec<Prop> = other
        .props()
        .filter(|prop| !OWN.contains(&base_name(prop)) && !prop.name.contains('.'))
        .filter(|prop| {
            !node
                .props()
                .any(|known| known.name == prop.name && known.value == prop.value)
        })
        .cloned()
        .collect();
    foreign.into_iter().for_each(|prop| node.push(prop));
}
