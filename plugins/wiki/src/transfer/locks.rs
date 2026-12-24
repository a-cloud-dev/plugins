use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;

use super::Problem;
use super::entities::Object;
use crate::restrictions;
use crate::tables::{Transfer, WikiPage};

const VIEW: &str = "view";
const EDIT: &str = "edit";

pub type Locks = BTreeMap<String, BTreeSet<String>>;

pub fn learn(locks: &mut Locks, object: &Object) {
    let names = ["owningContent", "content"].map(|name| object.get(name));
    let page = names.into_iter().find(|id| !id.is_empty());
    let kind = match object.get("type").to_lowercase().as_str() {
        "share" => return,
        EDIT => EDIT,
        _ => VIEW,
    };
    if let Some(page) = page {
        locks.entry(page).or_default().insert(kind.to_owned());
    }
}

pub fn told_of(page: Id, is_top: bool) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = statement(
        "SELECT DISTINCT g.kind FROM guard g JOIN restriction r ON r.id = g.restriction
         WHERE g.page = $1 AND (r.page = $1 OR $2) ORDER BY g.kind",
    )
    .bind(page)
    .bind(is_top)
    .rows()?;
    Ok(rows.into_iter().map(|(kind,)| kind).collect())
}

pub fn put_on(
    transfer: &mut Transfer,
    page: &WikiPage,
    (title, kinds): (&str, &[String]),
) -> Result<()> {
    if kinds.is_empty() {
        return Ok(());
    }
    let edit = kinds.iter().any(|kind| kind == EDIT).then_some(EDIT);
    let view = kinds.iter().any(|kind| kind != EDIT).then_some(VIEW);
    let kinds: Vec<&str> = view.into_iter().chain(edit).collect();
    restrictions::close(page.id, &transfer.person, &kinds)?;
    let kind = if view.is_some() {
        "locked"
    } else {
        "locked_edit"
    };
    transfer.note(Problem::new(kind, title, "").on(page.id));
    Ok(())
}
