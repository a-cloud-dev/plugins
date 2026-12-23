use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;

pub fn names<'a>(ids: impl Iterator<Item = &'a str>) -> Result<BTreeMap<String, String>> {
    let ids: BTreeSet<String> = ids.filter(|id| !id.is_empty()).map(str::to_owned).collect();
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let ids: Vec<String> = ids.into_iter().collect();
    let found = acloud::people(&ids)?;
    Ok(found.into_iter().map(|one| (one.id, one.name)).collect())
}
