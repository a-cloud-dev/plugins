use super::props::{CARD, DAV, Prop, props_of};
use super::refusal::{Answer, Refusal};
use super::xml::tree::Element;
use crate::vcard::{self, Node};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Match {
    Contains,
    Equals,
    StartsWith,
    EndsWith,
}

#[derive(Debug)]
struct Text {
    kind: Match,
    wanted: String,
    is_negated: bool,
}

#[derive(Debug)]
struct Param {
    name: String,
    is_absent: bool,
    text: Option<Text>,
}

#[derive(Debug)]
struct Filter {
    property: String,
    is_absent: bool,
    needs_all: bool,
    texts: Vec<Text>,
    params: Vec<Param>,
}

#[derive(Debug)]
pub struct Wanted {
    filters: Vec<Filter>,
    needs_all: bool,
}

pub enum Report {
    Query {
        props: Vec<Prop>,
        wanted: Wanted,
        limit: Option<usize>,
    },
    Multiget {
        props: Vec<Prop>,
        hrefs: Vec<String>,
    },
    Sync {
        props: Vec<Prop>,
        token: String,
        limit: Option<usize>,
    },
}

fn needs_all(element: &Element) -> bool {
    element.attr("test") == Some("allof")
}

fn all_of<'a>(element: &'a Element, name: &'a str) -> impl Iterator<Item = &'a Element> {
    let children = element.children.iter();
    children.filter(move |child| child.is(CARD, name))
}

fn text(element: &Element) -> Text {
    Text {
        kind: match element.attr("match-type") {
            Some("equals") => Match::Equals,
            Some("starts-with") => Match::StartsWith,
            Some("ends-with") => Match::EndsWith,
            _ => Match::Contains,
        },
        wanted: element.text.trim().to_lowercase(),
        is_negated: element.attr("negate-condition") == Some("yes"),
    }
}

fn param(element: &Element) -> Option<Param> {
    Some(Param {
        name: element.attr("name")?.to_uppercase(),
        is_absent: element.child(CARD, "is-not-defined").is_some(),
        text: element.child(CARD, "text-match").map(text),
    })
}

fn filter(element: &Element) -> Option<Filter> {
    Some(Filter {
        property: element.attr("name")?.to_uppercase(),
        is_absent: element.child(CARD, "is-not-defined").is_some(),
        needs_all: needs_all(element),
        texts: all_of(element, "text-match").map(text).collect(),
        params: all_of(element, "param-filter").filter_map(param).collect(),
    })
}

fn limit(root: &Element, space: &str) -> Option<usize> {
    let count = root.child(space, "limit")?.child(space, "nresults")?;
    count.text.trim().parse().ok().filter(|count| *count > 0)
}

fn query(root: &Element) -> Report {
    let outer = root.child(CARD, "filter");
    let filters = outer.map(|outer| all_of(outer, "prop-filter").filter_map(filter).collect());
    Report::Query {
        props: props_of(root.child(DAV, "prop")),
        wanted: Wanted {
            filters: filters.unwrap_or_default(),
            needs_all: outer.is_some_and(needs_all),
        },
        limit: limit(root, CARD),
    }
}

pub fn read(root: Option<&Element>) -> Answer<Report> {
    let root = root.ok_or_else(|| Refusal::bad_request("The report needs a body"))?;
    let props = || props_of(root.child(DAV, "prop"));
    if root.is(CARD, "addressbook-query") {
        return Ok(query(root));
    }
    if root.is(CARD, "addressbook-multiget") {
        let hrefs = root.children.iter().filter(|child| child.is(DAV, "href"));
        return Ok(Report::Multiget {
            props: props(),
            hrefs: hrefs.map(|href| href.text.trim().to_owned()).collect(),
        });
    }
    if root.is(DAV, "sync-collection") {
        let token = root.child(DAV, "sync-token");
        return Ok(Report::Sync {
            props: props(),
            token: token.map(|one| one.text.clone()).unwrap_or_default(),
            limit: limit(root, DAV),
        });
    }
    Err(Refusal::not_implemented("This report is not supported").naming("<d:supported-report/>"))
}

fn meets(mut tests: impl Iterator<Item = bool>, needs_all: bool) -> bool {
    if needs_all {
        tests.all(|test| test)
    } else {
        tests.any(|test| test)
    }
}

impl Text {
    fn is_in(&self, values: &[String]) -> bool {
        let wanted = self.wanted.as_str();
        let found = values.iter().any(|value| {
            let value = value.to_lowercase();
            match self.kind {
                Match::Contains => value.contains(wanted),
                Match::Equals => value == wanted,
                Match::StartsWith => value.starts_with(wanted),
                Match::EndsWith => value.ends_with(wanted),
            }
        });
        found != self.is_negated
    }
}

impl Param {
    fn is_met(&self, props: &[&vcard::Prop]) -> bool {
        let params = props.iter().flat_map(|prop| &prop.params);
        let values: Vec<String> = params
            .filter(|(name, _)| *name == self.name)
            .flat_map(|(_, value)| value.split(','))
            .map(|value| value.trim_matches('"').to_owned())
            .collect();
        match &self.text {
            _ if self.is_absent => values.is_empty(),
            _ if values.is_empty() => false,
            Some(text) => text.is_in(&values),
            None => true,
        }
    }
}

impl Filter {
    fn is_met(&self, node: &Node) -> bool {
        let props: Vec<&vcard::Prop> = vcard::props(node, &self.property).collect();
        if self.is_absent || props.is_empty() {
            return self.is_absent && props.is_empty();
        }
        if self.texts.is_empty() && self.params.is_empty() {
            return true;
        }
        let values: Vec<String> = props
            .iter()
            .map(|prop| vcard::unescape(&prop.value))
            .collect();
        let texts = self.texts.iter().map(|text| text.is_in(&values));
        let params = self.params.iter().map(|param| param.is_met(&props));
        meets(texts.chain(params), self.needs_all)
    }

    fn term(&self) -> Option<&str> {
        let is_sure = !self.is_absent
            && (self.needs_all || (self.texts.len() == 1 && self.params.is_empty()));
        let is_plain = |text: &&Text| {
            let plain = |one: char| one.is_ascii_alphanumeric() || " @.-_+".contains(one);
            !text.is_negated && !text.wanted.is_empty() && text.wanted.chars().all(plain)
        };
        let found = self.texts.iter().filter(|_| is_sure).find(is_plain)?;
        Some(&found.wanted)
    }
}

impl Wanted {
    pub fn is_everything(&self) -> bool {
        self.filters.is_empty()
    }

    pub fn is_met(&self, data: &str) -> bool {
        let Ok(node) = vcard::parse(data) else {
            return false;
        };
        let tests = self.filters.iter().map(|filter| filter.is_met(&node));
        self.is_everything() || meets(tests, self.needs_all)
    }

    pub fn term(&self) -> String {
        let is_sure = self.needs_all || self.filters.len() == 1;
        let filters = self.filters.iter().filter(|_| is_sure);
        filters
            .filter_map(Filter::term)
            .next()
            .unwrap_or_default()
            .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::super::xml::tree::parse;
    use super::{Report, Wanted, read};

    const CARD: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:1\r\nFN:Ada Berg\\, Dr.\r\nitem1.EMAIL;TYPE=WORK,pref:ada@exam\r\n ple.org\r\nEND:VCARD\r\n";

    fn wanted(test: &str, filters: &str) -> Wanted {
        let xml = format!(
            r#"<c:addressbook-query xmlns:c="urn:ietf:params:xml:ns:carddav" xmlns:d="DAV:"><d:prop><d:getetag/></d:prop><c:filter test="{test}">{filters}</c:filter></c:addressbook-query>"#
        );
        match read(parse(&xml).unwrap().as_ref()).unwrap() {
            Report::Query { wanted, .. } => wanted,
            _ => panic!("another report"),
        }
    }

    fn one(name: &str, inner: &str) -> String {
        format!(r#"<c:prop-filter name="{name}">{inner}</c:prop-filter>"#)
    }

    #[test]
    fn a_filter_reads_names_values_and_parameters() {
        let met = |inner: &str| wanted("anyof", inner).is_met(CARD);
        let text = |attrs: &str, text: &str| format!("<c:text-match {attrs}>{text}</c:text-match>");
        assert!(met(&one("email", &text("", "ADA@example"))));
        assert!(met(&one("FN", &text(r#"match-type="ends-with""#, ", dr."))));
        assert!(!met(&one("FN", &text(r#"match-type="equals""#, "ada"))));
        assert!(met(&one("FN", &text(r#"negate-condition="yes""#, "grace"))));
        assert!(!met(&one("TEL", &text(r#"negate-condition="yes""#, "1"))));
        assert!(met(&one("TEL", "<c:is-not-defined/>")) && !met(&one("TEL", "")));
        assert!(met(&one("FN", "")) && !met(&one("FN", "<c:is-not-defined/>")));
        let param =
            |inner: &str| format!(r#"<c:param-filter name="type">{inner}</c:param-filter>"#);
        assert!(met(&one("EMAIL", &param(&text("", "work")))));
        assert!(!met(&one("EMAIL", &param(&text("", "home")))));
        assert!(!met(&one("EMAIL", &param("<c:is-not-defined/>"))));
        assert!(met(&one("FN", &param("<c:is-not-defined/>"))));
    }

    #[test]
    fn all_or_any_of_the_filters_must_hold() {
        let ada = one("FN", "<c:text-match>ada</c:text-match>");
        let bob = one("FN", "<c:text-match>bob</c:text-match>");
        let both = format!("{ada}{bob}");
        assert!(wanted("anyof", &both).is_met(CARD));
        assert!(!wanted("allof", &both).is_met(CARD));
        assert!(wanted("allof", "").is_met(CARD));
        let inner = "<c:text-match>ada</c:text-match><c:text-match>bob</c:text-match>";
        assert!(wanted("anyof", &one("FN", inner)).is_met(CARD));
        let strict = one("FN", inner).replace("name=", r#"test="allof" name="#);
        assert!(!wanted("anyof", &strict).is_met(CARD));
    }

    #[test]
    fn the_database_only_narrows_what_a_filter_is_sure_of() {
        let ada = one("FN", "<c:text-match>Ada</c:text-match>");
        let comma = one("FN", "<c:text-match>Berg, Dr</c:text-match>");
        assert_eq!(wanted("anyof", &ada).term(), "ada");
        assert_eq!(wanted("anyof", &format!("{ada}{comma}")).term(), "");
        assert_eq!(wanted("allof", &format!("{comma}{ada}")).term(), "ada");
        assert_eq!(wanted("anyof", &comma).term(), "");
        assert_eq!(
            wanted("anyof", &one("FN", "<c:is-not-defined/>")).term(),
            ""
        );
    }
}
