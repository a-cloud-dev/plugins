pub mod access;
mod anchors;
mod asked;
mod changes;
mod drive;
mod entries;
mod history;
mod incoming;
mod index;
mod language;
mod leaving;
mod notify;
mod paths;
mod people;
mod projects;
mod remarks;
mod room;
mod screens;
pub mod tables;
mod templates;

#[acloud::search_source]
fn findable(after: Option<String>, limit: u32) -> acloud::Result<acloud::search::Batch> {
    index::everything(after, limit)
}
