use chrono::NaiveDateTime;

use super::props::{CAL, DAV, Prop, props_of};
use super::refusal::{Answer, Refusal};
use super::xml::tree::Element;

const FIRST: i64 = -62_135_596_800;
const LAST: i64 = 253_402_300_799;

pub enum Report {
    Query {
        props: Vec<Prop>,
        kind: Option<String>,
        range: Option<(i64, i64)>,
    },
    Multiget {
        props: Vec<Prop>,
        hrefs: Vec<String>,
    },
    Sync {
        props: Vec<Prop>,
        token: String,
    },
}

fn moment(element: &Element, name: &str, otherwise: i64) -> Answer<i64> {
    let Some(text) = element.attr(name) else {
        return Ok(otherwise);
    };
    NaiveDateTime::parse_from_str(text.trim(), "%Y%m%dT%H%M%SZ")
        .map(|at| at.and_utc().timestamp())
        .map_err(|_| Refusal::bad_request("The time-range needs UTC date-times"))
}

fn query(root: &Element) -> Answer<Report> {
    let props = props_of(root.child(DAV, "prop"));
    let outer = root
        .child(CAL, "filter")
        .and_then(|filter| filter.child(CAL, "comp-filter"));
    let Some(outer) = outer else {
        return Ok(Report::Query {
            props,
            kind: None,
            range: None,
        });
    };
    let wanted = outer.child(CAL, "comp-filter").unwrap_or(outer);
    let time = wanted
        .child(CAL, "time-range")
        .or_else(|| outer.child(CAL, "time-range"));
    let range = match time {
        Some(time) => Some((moment(time, "start", FIRST)?, moment(time, "end", LAST)?)),
        None => None,
    };
    let kind = wanted.attr("name").filter(|name| *name != "VCALENDAR");
    Ok(Report::Query {
        props,
        kind: kind.map(str::to_uppercase),
        range,
    })
}

pub fn read(root: Option<&Element>) -> Answer<Report> {
    let root = root.ok_or_else(|| Refusal::bad_request("The report needs a body"))?;
    let props = || props_of(root.child(DAV, "prop"));
    if root.is(CAL, "calendar-query") {
        return query(root);
    }
    if root.is(CAL, "calendar-multiget") {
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
            token: token
                .map(|one| one.text.trim().to_owned())
                .unwrap_or_default(),
        });
    }
    Err(Refusal::not_implemented("This report is not supported"))
}
