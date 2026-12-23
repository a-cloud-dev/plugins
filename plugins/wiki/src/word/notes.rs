use std::collections::BTreeMap;

use super::xml::{Step, each, local, value};
use crate::markup::escape;

pub fn read(kind: &str, text: &str, into: &mut BTreeMap<String, String>) {
    let mut id = String::new();
    let mut is_text = false;
    each(text, |step| match step {
        Step::Opens(tag) => match local(tag.name().as_ref()) {
            name if name == kind => {
                id = format!("{kind}:{}", value(tag, "id").unwrap_or_default());
            }
            "t" => is_text = true,
            _ => {}
        },
        Step::Closes("t") => is_text = false,
        Step::Closes("p") => into.entry(id.clone()).or_default().push(' '),
        Step::Closes(_) => {}
        Step::Says(text) if is_text => into.entry(id.clone()).or_default().push_str(text),
        Step::Says(_) => {}
    });
}

pub fn list(wanted: &[String], known: &BTreeMap<String, String>) -> String {
    if wanted.is_empty() {
        return String::new();
    }
    let items = wanted.iter().map(|id| {
        let text = known.get(id).map_or("", |text| text.trim());
        format!("<li>{}</li>", escape(text))
    });
    format!("<hr><ol>{}</ol>", items.collect::<String>())
}
