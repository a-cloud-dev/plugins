use acloud::directory;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee};

use crate::access;
use crate::names::Names;
use crate::tables::{NewSavedFilter, SavedFilter};
use crate::{dates, fail, input};

const FILTER_LIMIT: usize = 200;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct FilterInput {
    pub name: String,
    pub query: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct FilterView {
    pub id: i64,
    pub name: String,
    pub query: String,
    pub owner_id: String,
    pub owner_name: String,
    pub mine: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ShareInput {
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub group_id: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ShareView {
    pub id: i64,
    pub user_id: Option<String>,
    pub group_id: Option<String>,
    pub name: String,
}

fn views(found: Vec<SavedFilter>) -> Result<Vec<FilterView>> {
    let person = access::person();
    let names = Names::load(found.iter().map(|f| f.owner_id.clone()))?;
    let mut views: Vec<FilterView> = found
        .into_iter()
        .map(|f| FilterView {
            id: f.id.get(),
            mine: f.owner_id == person,
            owner_name: names.get(&f.owner_id).unwrap_or_default(),
            owner_id: f.owner_id,
            name: f.name,
            query: f.query,
        })
        .collect();
    views.sort_by_key(|f| (!f.mine, f.name.to_lowercase()));
    views.truncate(FILTER_LIMIT);
    Ok(views)
}

pub fn list() -> Result<Vec<FilterView>> {
    let ids = sharing::accessible("saved_filter", "view")?;
    let found = SavedFilter::query()
        .filter(
            SavedFilter::ID.is_in(
                ids.iter()
                    .filter_map(|h| h.id.parse::<i64>().ok())
                    .map(Id::from),
            ),
        )
        .all()?;
    views(found)
}

fn owned(id: i64) -> Result<SavedFilter> {
    SavedFilter::find(Id::from(id))?
        .filter(|f| f.owner_id == access::person())
        .ok_or_else(fail::not_found)
}

fn view(filter: SavedFilter) -> Result<FilterView> {
    views(vec![filter])?.pop().ok_or_else(fail::not_found)
}

pub fn create(input: &FilterInput) -> Result<FilterView> {
    let name = input::name(&input.name, 80)?;
    super::check(&input.query)?;
    let filter = SavedFilter::insert(NewSavedFilter {
        owner_id: access::person(),
        name,
        query: input.query.clone(),
        created_at: dates::now(),
    })?;
    filter.resource().register()?;
    view(filter)
}

pub fn update(id: i64, input: &FilterInput) -> Result<FilterView> {
    let mut filter = owned(id)?;
    filter.name = input::name(&input.name, 80)?;
    super::check(&input.query)?;
    filter.query = input.query.clone();
    filter.update()?;
    view(filter)
}

pub fn remove(id: i64) -> Result<()> {
    let filter = owned(id)?;
    filter.resource().unregister()?;
    SavedFilter::delete(filter.id)
}

pub fn shares(id: i64) -> Result<Vec<ShareView>> {
    let shares = owned(id)?.resource().shares()?;
    let wanted: Vec<Grantee> = shares.iter().map(|s| s.grantee.clone()).collect();
    let parties = directory::lookup(&wanted)?;
    Ok(shares
        .into_iter()
        .map(|share| {
            let name = parties
                .iter()
                .find(|p| p.grantee() == share.grantee)
                .map_or_else(String::new, |p| p.name.clone());
            let (user_id, group_id) = match share.grantee {
                Grantee::User(id) => (Some(id), None),
                Grantee::Group(id) => (None, Some(id)),
            };
            ShareView {
                id: share.id,
                user_id,
                group_id,
                name,
            }
        })
        .collect())
}

pub fn share(id: i64, input: ShareInput) -> Result<Vec<ShareView>> {
    let filter = owned(id)?;
    let grantee = access::grantee(input.user_id, input.group_id)?;
    if directory::lookup(std::slice::from_ref(&grantee))?.is_empty() {
        return Err(fail::invalid(
            "This person or group does not exist.",
            "Diese Person oder Gruppe gibt es nicht.",
        ));
    }
    filter.resource().share(&grantee, &["view"])?;
    shares(id)
}

pub fn unshare(id: i64, share: i64) -> Result<Vec<ShareView>> {
    let filter = owned(id)?;
    if !filter.resource().shares()?.iter().any(|s| s.id == share) {
        return Err(fail::not_found());
    }
    sharing::revoke(share)?;
    shares(id)
}
