use super::xml::tree::Element;
use super::xml::write::escape_into;

pub const DAV: &str = "DAV:";
pub const CAL: &str = "urn:ietf:params:xml:ns:caldav";
const OC: &str = "http://owncloud.org/ns";
const CS: &str = "http://calendarserver.org/ns/";
const IC: &str = "http://apple.com/ns/ical/";

macro_rules! known {
    ($($known:ident = $space:ident $tag:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Known { $($known),* }

        const TABLE: &[(Known, &str, &str)] = &[$((Known::$known, $space, $tag)),*];
    };
}

known! {
    ResourceType = DAV "d:resourcetype",
    ContentLength = DAV "d:getcontentlength",
    ContentType = DAV "d:getcontenttype",
    ETag = DAV "d:getetag",
    LastModified = DAV "d:getlastmodified",
    DisplayName = DAV "d:displayname",
    CurrentUserPrincipal = DAV "d:current-user-principal",
    PrincipalUrl = DAV "d:principal-URL",
    SyncToken = DAV "d:sync-token",
    SupportedReportSet = DAV "d:supported-report-set",
    Owner = DAV "d:owner",
    CurrentUserPrivilegeSet = DAV "d:current-user-privilege-set",
    SupportedComponents = CAL "cal:supported-calendar-component-set",
    CalendarDescription = CAL "cal:calendar-description",
    CalendarTimezone = CAL "cal:calendar-timezone",
    CalendarData = CAL "cal:calendar-data",
    MaxResourceSize = CAL "cal:max-resource-size",
    GetCtag = CS "cs:getctag",
    AllowedSharingModes = CS "cs:allowed-sharing-modes",
    CalendarColor = IC "ic:calendar-color",
    OwnerPrincipal = OC "oc:owner-principal",
    ReadOnly = OC "oc:read-only",
    Invite = OC "oc:invite",
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prop {
    pub known: Option<Known>,
    pub empty: String,
}

fn local(tag: &str) -> &str {
    tag.split_once(':').map_or(tag, |(_, name)| name)
}

impl Prop {
    pub fn of(element: &Element) -> Self {
        let found = TABLE
            .iter()
            .find(|(_, space, tag)| *space == element.ns && local(tag) == element.name);
        if let Some((known, _, _)) = found {
            return (*known).into();
        }
        let mut empty = format!("<{} xmlns=\"", element.name);
        escape_into(&mut empty, &element.ns);
        empty.push_str("\"/>");
        Self { known: None, empty }
    }

    pub fn every() -> Vec<Self> {
        TABLE.iter().map(|(known, _, _)| (*known).into()).collect()
    }
}

impl From<Known> for Prop {
    fn from(known: Known) -> Self {
        let tag = TABLE.iter().find(|(one, _, _)| *one == known);
        let tag = tag.map_or("d:unknown", |(_, _, tag)| *tag);
        Self {
            known: Some(known),
            empty: format!("<{tag}/>"),
        }
    }
}

pub fn props_of(element: Option<&Element>) -> Vec<Prop> {
    element
        .map(|prop| prop.children.iter().map(Prop::of).collect())
        .unwrap_or_default()
}
