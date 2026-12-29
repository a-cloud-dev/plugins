use std::collections::HashMap;

use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::{self, history};
use crate::tables::{FixVersion, NewWebLink, WebLink};
use crate::{dates, fail, input, signals};

const MOST_LINKS: i64 = 30;
const LONGEST_ADDRESS: usize = 2000;
const LONGEST_TITLE: usize = 200;

#[acloud::data]
#[derive(Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    Issue(i64),
    Version(i64),
    Project(i64),
}

#[acloud::data]
pub struct WebLinkInput {
    #[serde(default)]
    pub title: String,
    pub url: String,
}

#[acloud::data]
pub struct WebLinkView {
    pub id: i64,
    pub title: String,
    pub url: String,
}

impl From<WebLink> for WebLinkView {
    fn from(link: WebLink) -> Self {
        Self {
            id: link.id.get(),
            title: link.title,
            url: link.url,
        }
    }
}

impl Place {
    fn of(link: &WebLink) -> Result<Self> {
        match (link.issue_id, link.version_id, link.project_id) {
            (Some(id), _, _) => Ok(Self::Issue(id)),
            (_, Some(id), _) => Ok(Self::Version(id)),
            (_, _, Some(id)) => Ok(Self::Project(id)),
            _ => Err(fail::not_found()),
        }
    }

    fn may_change(self) -> Result<()> {
        match self {
            Self::Issue(id) => issue::load(id, Level::Member).map(drop),
            Self::Project(id) => access::project(id, Level::Admin).map(drop),
            Self::Version(id) => {
                let version = FixVersion::find(Id::from(id))?.ok_or_else(fail::not_found)?;
                access::project(version.project_id, Level::Admin).map(drop)
            }
        }
    }

    fn note(self, before: Option<&str>, after: Option<&str>) -> Result<()> {
        let Self::Issue(id) = self else {
            return Ok(());
        };
        let named = |title: Option<&str>| title.map(|title| format!("web {title}"));
        history::activity(id, "link", named(before), named(after))?;
        let loaded = issue::load(id, Level::Member)?;
        signals::issue_changed(&loaded.issue, &loaded.project.key)
    }
}

pub fn is_address(text: &str) -> bool {
    let host = text
        .strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next());
    let is_clean = text.chars().all(|c| !c.is_whitespace() && !c.is_control());
    host.is_some_and(|host| !host.is_empty()) && is_clean && text.len() <= LONGEST_ADDRESS
}

fn address(text: &str) -> Result<String> {
    let text = text.trim();
    if !is_address(text) {
        return Err(fail::invalid(
            "The address starts with https://.",
            "Die Adresse beginnt mit https://.",
        ));
    }
    Ok(text.to_owned())
}

fn title(wanted: &WebLinkInput, url: &str) -> Result<String> {
    if !wanted.title.trim().is_empty() {
        return input::name(&wanted.title, LONGEST_TITLE);
    }
    let bare = url.trim_start_matches("https://").trim_end_matches('/');
    Ok(bare.chars().take(LONGEST_TITLE).collect())
}

fn held(place: Place) -> acloud::db::Select<WebLink> {
    let all = WebLink::query();
    match place {
        Place::Issue(id) => all.filter(WebLink::ISSUE_ID.eq(id)),
        Place::Version(id) => all.filter(WebLink::VERSION_ID.eq(id)),
        Place::Project(id) => all.filter(WebLink::PROJECT_ID.eq(id)),
    }
}

pub fn list(place: Place) -> Result<Vec<WebLinkView>> {
    let found = held(place).order_by("id").all()?;
    Ok(found.into_iter().map(WebLinkView::from).collect())
}

pub fn of_versions(ids: &[i64]) -> Result<HashMap<i64, Vec<WebLinkView>>> {
    let found = WebLink::query()
        .filter(WebLink::VERSION_ID.is_in(ids.to_vec()))
        .order_by("id")
        .all()?;
    let mut by_version: HashMap<i64, Vec<WebLinkView>> = HashMap::new();
    for link in found {
        if let Some(id) = link.version_id {
            by_version.entry(id).or_default().push(link.into());
        }
    }
    Ok(by_version)
}

fn insert(place: Place, title: String, url: String) -> Result<()> {
    let (issue_id, version_id, project_id) = match place {
        Place::Issue(id) => (Some(id), None, None),
        Place::Version(id) => (None, Some(id), None),
        Place::Project(id) => (None, None, Some(id)),
    };
    WebLink::insert(NewWebLink {
        issue_id,
        version_id,
        project_id,
        title,
        url,
        created_by: access::person(),
        created_at: dates::now(),
    })
    .map(drop)
}

pub fn add(place: Place, wanted: &WebLinkInput) -> Result<()> {
    place.may_change()?;
    let url = address(&wanted.url)?;
    let title = title(wanted, &url)?;
    if held(place).count()? >= MOST_LINKS {
        return Err(fail::invalid(
            "There is room for 30 links.",
            "Es ist Platz für 30 Links.",
        ));
    }
    insert(place, title.clone(), url)?;
    place.note(None, Some(&title))
}

pub fn change(id: i64, wanted: &WebLinkInput) -> Result<()> {
    let mut link = WebLink::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    Place::of(&link)?.may_change()?;
    link.url = address(&wanted.url)?;
    link.title = title(wanted, &link.url)?;
    link.update().map(drop)
}

pub fn remove(id: i64) -> Result<()> {
    let link = WebLink::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let place = Place::of(&link)?;
    place.may_change()?;
    WebLink::delete(link.id)?;
    place.note(Some(&link.title), None)
}

pub fn copy(from: i64, to: i64) -> Result<()> {
    list(Place::Issue(from))?
        .into_iter()
        .try_for_each(|link| insert(Place::Issue(to), link.title, link.url))
}
