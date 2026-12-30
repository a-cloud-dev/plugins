pub mod access;
mod anchors;
mod asked;
mod beginning;
mod changes;
mod code;
mod contents;
mod desk;
mod doi;
mod drive;
mod effort;
mod entries;
mod history;
mod incoming;
mod index;
mod language;
mod leaving;
mod links;
mod long;
mod marks;
mod notify;
mod paths;
mod people;
mod projects;
mod remarks;
mod room;
mod screens;
mod shelf;
mod sources;
pub mod tables;
mod taking;
mod templates;
pub mod tidying;
mod unpacking;
mod views;
mod work;
mod zotero;

#[acloud::search_source]
fn findable(after: Option<String>, limit: u32) -> acloud::Result<acloud::search::Batch> {
    index::everything(after, limit)
}
