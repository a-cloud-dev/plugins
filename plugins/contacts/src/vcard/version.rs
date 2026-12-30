use acloud_dav::lines::Item;

use super::read::{self, base_name};
use super::write::day_prop;
use super::{Node, Prop};

const DAYS: [&str; 3] = ["BDAY", "X-ABDATE", "ANNIVERSARY"];
const NEWER: &str = "4.0";

type Params = Vec<(String, String)>;

fn kinds(prop: &Prop) -> Vec<String> {
    let given = prop.params.iter().filter(|(key, _)| key == "TYPE");
    given
        .flat_map(|(_, value)| value.trim_matches('"').split(','))
        .map(|kind| kind.trim().to_owned())
        .collect()
}

fn rebuilt(prop: &Prop, params: Params, value: &str) -> Prop {
    let mut built = Prop::new(&prop.name, &[], value);
    built.params = params;
    built
}

fn others(prop: &Prop, without: &[&str]) -> Params {
    let kept = prop.params.iter();
    kept.filter(|(key, _)| !without.contains(&key.as_str()))
        .cloned()
        .collect()
}

fn newer(prop: &Prop) -> Prop {
    let given = kinds(prop);
    let is = |kind: &str, name: &str| kind.eq_ignore_ascii_case(name);
    let is_first = given.iter().any(|kind| is(kind, "pref"));
    if !is_first && !given.iter().any(|kind| is(kind, "internet")) {
        return prop.clone();
    }
    let mut params = others(prop, &["TYPE"]);
    let kept = given
        .into_iter()
        .filter(|kind| !is(kind, "pref") && !is(kind, "internet"));
    params.extend(kept.map(|kind| ("TYPE".to_owned(), kind)));
    if is_first {
        params.push(("PREF".to_owned(), "1".to_owned()));
    }
    rebuilt(prop, params, &prop.value)
}

fn older(prop: &Prop) -> Prop {
    let number = prop.value.strip_prefix("tel:");
    let is_first = prop.param("PREF") == Some("1");
    if number.is_none() && prop.param("PREF").is_none() {
        return prop.clone();
    }
    let dropped: &[&str] = match number {
        Some(_) => &["PREF", "VALUE"],
        None => &["PREF"],
    };
    let mut params = others(prop, dropped);
    if is_first {
        params.push(("TYPE".to_owned(), "pref".to_owned()));
    }
    rebuilt(prop, params, number.unwrap_or(&prop.value))
}

fn day(node: &Node, prop: &Prop, is_newer: bool) -> Prop {
    let held = read::day_in(prop);
    let mut wanted = day_prop(node, &prop.name, &held);
    if is_newer {
        wanted.value = match held.strip_prefix("--") {
            Some(rest) => format!("--{}", rest.replace('-', "")),
            None => held.replace('-', ""),
        };
    }
    wanted
        .params
        .extend(others(prop, &["X-APPLE-OMIT-YEAR", "VALUE"]));
    wanted
}

pub fn as_version(node: &Node, version: &str) -> Node {
    let mut wanted = node.clone();
    wanted.replace(Prop::new("VERSION", &[], version));
    if read::first_text(node, "VERSION") == version {
        return wanted;
    }
    let shape = wanted.clone();
    let is_newer = version == NEWER;
    for item in &mut wanted.items {
        let Item::Prop(prop) = item else { continue };
        *prop = if DAYS.contains(&base_name(prop)) {
            day(&shape, prop, is_newer)
        } else if is_newer {
            newer(prop)
        } else {
            older(prop)
        };
    }
    wanted
}

#[cfg(test)]
mod tests {
    use super::as_version;
    use crate::vcard::{fields, parse};

    const CARD: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:a\r\nN:Lund;Ida;;;\r\nFN:Ida Lund\r\n\
        TEL;TYPE=CELL;TYPE=pref:0155 50117915\r\nEMAIL;TYPE=INTERNET;TYPE=HOME:ida@example.com\r\n\
        BDAY;X-APPLE-OMIT-YEAR=1604:1604-04-12\r\nitem1.X-ABDATE:2010-06-05\r\n\
        item1.X-ABLabel:_$!<Anniversary>!$_\r\nX-ODD;A=b:c\r\nEND:VCARD\r\n";

    #[test]
    fn a_card_is_the_same_person_in_both_versions() {
        let old = parse(CARD).expect("a card");
        let new = as_version(&old, "4.0");
        let text = new.render();
        for line in [
            "VERSION:4.0",
            "BDAY:--0412",
            "X-ABDATE:20100605",
            "PREF=1",
            "X-ODD;A=b:c",
        ] {
            assert!(text.contains(line), "{line} in {text}");
        }
        assert!(
            !text.contains("INTERNET") && !text.contains("OMIT"),
            "{text}"
        );
        assert_eq!(fields(&new), fields(&old));

        let back = as_version(&parse(&text).expect("a card"), "3.0");
        assert_eq!(fields(&back), fields(&old));
        assert!(back.render().contains("X-APPLE-OMIT-YEAR=1604:1604-04-12"));
    }
}
