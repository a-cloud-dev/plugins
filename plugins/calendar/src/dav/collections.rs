use acloud::http::Response;

use super::Call;
use super::boxes::Kind;
use super::multistatus::answer;
use super::propfind::open;
use super::props::{CAL, DAV, Known, Prop};
use super::refusal::{Answer, Refusal};
use super::xml::tree::Element;
use super::xml::write::escape_into;
use crate::store::{self, Patch};

struct Assignment<'a> {
    prop: Prop,
    element: &'a Element,
    is_set: bool,
}

fn assignments(root: Option<&Element>) -> Vec<Assignment<'_>> {
    let actions = root
        .map(|root| root.children.as_slice())
        .unwrap_or_default();
    actions
        .iter()
        .filter(|action| action.is(DAV, "set") || action.is(DAV, "remove"))
        .filter_map(|action| Some((action.is(DAV, "set"), action.child(DAV, "prop")?)))
        .flat_map(|(is_set, prop)| {
            prop.children.iter().map(move |element| Assignment {
                prop: Prop::of(element),
                element,
                is_set,
            })
        })
        .collect()
}

fn apply(patch: &mut Patch, change: &Assignment<'_>) -> bool {
    let field = match change.prop.known {
        Some(Known::DisplayName) => &mut patch.title,
        Some(Known::CalendarDescription) => &mut patch.description,
        Some(Known::CalendarColor) => &mut patch.color,
        Some(Known::CalendarTimezone) => &mut patch.timezone,
        _ => return false,
    };
    *field = Some(if change.is_set {
        change.element.text.trim().to_owned()
    } else {
        String::new()
    });
    true
}

fn components(changes: &[Assignment<'_>]) -> Vec<String> {
    changes
        .iter()
        .filter(|change| change.prop.known == Some(Known::SupportedComponents))
        .flat_map(|change| &change.element.children)
        .filter(|component| component.is(CAL, "comp"))
        .filter_map(|component| component.attr("name"))
        .map(str::to_uppercase)
        .collect()
}

fn declares_calendar(changes: &[Assignment<'_>]) -> bool {
    changes.iter().any(|change| {
        change.prop.known == Some(Known::ResourceType)
            && change.element.child(CAL, "calendar").is_some()
    })
}

pub fn make(call: &Call, is_mkcol: bool) -> Answer<Response> {
    let place = call.place();
    let [name] = place.as_slice() else {
        let reason = "Collections live directly below the home";
        return Err(Refusal::not_allowed(reason));
    };
    let root = call.question()?;
    let changes = assignments(root.as_ref());
    if is_mkcol && !declares_calendar(&changes) {
        let reason = "Only calendars can be created here";
        return Err(Refusal::forbidden(reason));
    }
    if Kind::of(name).is_some() {
        return Err(store::Fault::Exists.into());
    }
    let mut patch = Patch::default();
    for change in &changes {
        apply(&mut patch, change);
    }
    store::create(name, patch.into_details(), components(&changes))?;
    Ok(super::plain(201, &[]))
}

fn block(out: &mut String, props: &[Prop], status: &str) {
    if props.is_empty() {
        return;
    }
    out.push_str("<d:propstat><d:prop>");
    props.iter().for_each(|prop| out.push_str(&prop.empty));
    out.push_str("</d:prop><d:status>HTTP/1.1 ");
    out.push_str(status);
    out.push_str("</d:status></d:propstat>");
}

fn outcome(href: &str, accepted: &[Prop], refused: &[Prop]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:multistatus xmlns:d=\"DAV:\" xmlns:oc=\"http://owncloud.org/ns\" xmlns:cal=\"urn:ietf:params:xml:ns:caldav\" xmlns:cs=\"http://calendarserver.org/ns/\" xmlns:ic=\"http://apple.com/ns/ical/\"><d:response><d:href>",
    );
    escape_into(&mut out, href);
    out.push_str("</d:href>");
    if refused.is_empty() {
        block(&mut out, accepted, "200 OK");
    } else {
        block(&mut out, accepted, "424 Failed Dependency");
        block(&mut out, refused, "403 Forbidden");
    }
    out.push_str("</d:response></d:multistatus>");
    out
}

pub fn proppatch(call: &Call) -> Answer<Response> {
    let place = call.place();
    let [name] = place.as_slice() else {
        let reason = "Only calendars have properties to change";
        return Err(Refusal::forbidden(reason));
    };
    let root = call.question()?;
    let access = open(name)?;
    let mut patch = Patch::default();
    let (accepted, refused): (Vec<_>, Vec<_>) = assignments(root.as_ref())
        .into_iter()
        .partition(|change| apply(&mut patch, change));
    if refused.is_empty() {
        if !access.role.can_manage() {
            let reason = "Only the owner or a manager changes the properties of a shared calendar";
            return Err(Refusal::forbidden(reason));
        }
        store::update(&access.calendar, patch)?;
        store::tell(&access.calendar)?;
    }
    let props = |changes: Vec<Assignment<'_>>| -> Vec<Prop> {
        changes.into_iter().map(|change| change.prop).collect()
    };
    answer(outcome(
        &call.prefix(name),
        &props(accepted),
        &props(refused),
    ))
}
