use acloud::http::Response;

use super::books::is_shared_name;
use super::props::{CARD, DAV, Known, Prop};
use super::refusal::{Answer, Refusal};
use super::xml::tree::Element;
use super::xml::write::escape_into;
use super::{Call, XML, plain};
use crate::shelf::{self, Face, Fault};
use crate::text::cut;

const LONGEST: usize = 200;
const LONGEST_NAME: usize = 250;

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

fn apply(face: &mut Face, change: &Assignment<'_>) -> bool {
    let text = cut(change.element.text.trim(), LONGEST).to_owned();
    match change.prop.known {
        Some(Known::DisplayName) if change.is_set && !text.is_empty() => face.name = text,
        Some(Known::DisplayName) => {}
        Some(Known::Description) if change.is_set => face.description = text,
        Some(Known::Description) => face.description.clear(),
        _ => return false,
    }
    true
}

fn declares_book(changes: &[Assignment<'_>]) -> bool {
    changes.iter().any(|change| {
        change.prop.known == Some(Known::ResourceType)
            && change.element.child(CARD, "addressbook").is_some()
    })
}

pub fn make(call: &Call<'_>) -> Answer<Response> {
    let place = call.place();
    let [name] = place.as_slice() else {
        let reason = "Address books live directly below the home";
        return Err(Refusal::not_allowed(reason));
    };
    let root = call.question()?;
    let changes = assignments(root.as_ref());
    if !declares_book(&changes) {
        let reason = "Only address books can be created here";
        return Err(Refusal::forbidden(reason));
    }
    if is_shared_name(name) || name.len() > LONGEST_NAME || name.contains(char::is_control) {
        let reason = "An address book cannot have this name";
        return Err(Refusal::forbidden(reason));
    }
    let mut face = Face::from(cut(name, LONGEST));
    for change in &changes {
        apply(&mut face, change);
    }
    let made = shelf::create_at(name, face);
    made.map_err(|fault| match fault {
        Fault::Platform(error) => error.into(),
        other => Refusal::from(other),
    })?;
    Ok(plain(201, &[]))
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
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:multistatus xmlns:d=\"DAV:\" xmlns:oc=\"http://owncloud.org/ns\" xmlns:card=\"urn:ietf:params:xml:ns:carddav\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>",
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

pub fn proppatch(call: &Call<'_>) -> Answer<Response> {
    let place = call.place();
    let [name] = place.as_slice() else {
        let reason = "Only address books have properties to change";
        return Err(Refusal::forbidden(reason));
    };
    let root = call.question()?;
    let book = call.library()?.take(name)?;
    let mut face = Face {
        name: book.shelf.name.clone(),
        description: book.shelf.description.clone(),
        colour: book.shelf.colour.clone(),
    };
    let (accepted, refused): (Vec<_>, Vec<_>) = assignments(root.as_ref())
        .into_iter()
        .partition(|change| apply(&mut face, change));
    if refused.is_empty() {
        shelf::update(&book.shelf, face)?;
    }
    let props = |changes: Vec<Assignment<'_>>| -> Vec<Prop> {
        changes.into_iter().map(|change| change.prop).collect()
    };
    let body = outcome(&call.prefix(name), &props(accepted), &props(refused));
    Ok(Response::new(207, XML, body))
}
