use std::collections::{BTreeMap, HashSet};

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::{indexing, walking};

pub const AT_ONCE: usize = 500;
const PAGE: i64 = 5_000;

pub fn still(person: Option<&str>, ids: &[String]) -> Result<HashSet<String>> {
    let mut open = HashSet::new();
    for ids in ids.chunks(AT_ONCE) {
        open.extend(files::still(person, ids)?);
    }
    Ok(open)
}

pub fn for_person(person: &str, ids: &[String]) -> Result<HashSet<String>> {
    match still(Some(person), ids) {
        Err(error) if walking::is_gone(&error) => Ok(HashSet::new()),
        found => found,
    }
}

pub fn is_for(person: &str, id: &str) -> Result<bool> {
    Ok(for_person(person, &[id.to_owned()])?.contains(id))
}

pub fn for_owners(photos: Vec<(i64, String, String)>) -> Result<Vec<i64>> {
    let mut of_each: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    for (id, person, file) in photos {
        of_each.entry(person).or_default().push((id, file));
    }
    let mut found = Vec::new();
    for (person, photos) in of_each {
        let files: Vec<String> = photos.iter().map(|(_, file)| file.clone()).collect();
        let open = for_person(&person, &files)?;
        for (id, file) in photos {
            if open.contains(&file) {
                found.push(id);
            } else {
                indexing::hide_one(id)?;
            }
        }
    }
    Ok(found)
}

pub fn are_all(ids: &[String]) -> Result<bool> {
    let open = still(None, ids)?;
    Ok(ids.iter().all(|id| open.contains(id)))
}

pub fn shut(person: &str) -> Result<Vec<i64>> {
    let mut shut = Vec::new();
    let mut last = 0;
    loop {
        let rows: Vec<(i64, String)> = statement(
            r#"SELECT "id", "file" FROM "photo" WHERE "person" = $1 AND "id" > $2
               ORDER BY "id" LIMIT $3"#,
        )
        .bind(person.to_owned())
        .bind(last)
        .bind(PAGE)
        .rows()?;
        let Some((newest, _)) = rows.last() else {
            return Ok(shut);
        };
        last = *newest;
        let (ids, files): (Vec<i64>, Vec<String>) = rows.into_iter().unzip();
        let open = still(None, &files)?;
        let all = ids.into_iter().zip(files);
        shut.extend(all.filter_map(|(id, file)| (!open.contains(&file)).then_some(id)));
    }
}

fn is_open(id: &str) -> Result<bool> {
    match files::get(id) {
        Ok(_) => Ok(true),
        Err(error) if walking::is_gone(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

pub fn first<T>(all: Vec<T>, file: impl Fn(&T) -> &str, most: usize) -> Result<Vec<T>> {
    let ids: Vec<String> = all.iter().map(|one| file(one).to_owned()).collect();
    let known = still(None, &ids)?;
    let mut found = Vec::new();
    for one in all {
        if found.len() >= most {
            break;
        }
        if known.contains(file(&one)) || is_open(file(&one))? {
            found.push(one);
        }
    }
    Ok(found)
}

pub fn of(photos: &[(i64, String)]) -> Result<HashSet<i64>> {
    let open = first(photos.iter().collect(), |(_, file)| file, photos.len())?;
    Ok(open.into_iter().map(|(id, _)| *id).collect())
}
