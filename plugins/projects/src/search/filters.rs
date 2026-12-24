use acloud::prelude::*;
use acloud::sharing;

use super::subscriptions;
use crate::access;
use crate::names::Names;
use crate::tables::{NewSavedFilter, SavedFilter};
use crate::{dates, fail, input, once};

const FILTER_LIMIT: usize = 200;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct FilterInput {
    pub name: String,
    pub query: String,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct FilterView {
    pub id: i64,
    pub name: String,
    pub query: String,
    pub owner_id: String,
    pub owner_name: String,
    pub mine: bool,
    pub days: Vec<i32>,
}

fn views(found: Vec<SavedFilter>) -> Result<Vec<FilterView>> {
    let person = access::person();
    let held = subscriptions::mine()?;
    let names = Names::load(found.iter().map(|f| f.owner_id.clone()))?;
    let mut views: Vec<FilterView> = found
        .into_iter()
        .map(|f| FilterView {
            id: f.id.get(),
            days: held
                .iter()
                .find(|one| one.filter_id == f.id.get())
                .map_or_else(Vec::new, |one| one.days.0.clone()),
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
    once::of("filters".to_owned(), read)
}

fn read() -> Result<Vec<FilterView>> {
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

pub fn query_of(name: &str) -> Result<Option<String>> {
    let lower = name.to_lowercase();
    let fits = |id: i64, held: &str| held.to_lowercase() == lower || id.to_string() == name;
    if access::is_acting() {
        let own = SavedFilter::OWNER_ID.eq(access::person());
        let found = SavedFilter::query().filter(own).all()?;
        let mut found = found.into_iter();
        return Ok(found.find(|f| fits(f.id.get(), &f.name)).map(|f| f.query));
    }
    let mut found = list()?.into_iter();
    Ok(found.find(|f| fits(f.id, &f.name)).map(|f| f.query))
}

pub fn open(id: i64) -> Result<Option<FilterView>> {
    Ok(list()?.into_iter().find(|filter| filter.id == id))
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
    subscriptions::learn(&filter.query)?;
    view(filter)
}

pub fn remove(id: i64) -> Result<()> {
    let filter = owned(id)?;
    filter.resource().unregister()?;
    SavedFilter::delete(filter.id)
}
