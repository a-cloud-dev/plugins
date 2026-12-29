use std::collections::{HashMap, HashSet};

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::walking;

const MOST_ALONE: usize = 60;

fn may_open(file: &str) -> Result<bool> {
    match files::get(file) {
        Ok(_) => Ok(true),
        Err(error) if walking::is_gone(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

fn through_folders(photos: &[i64]) -> Result<HashSet<i64>> {
    let rows: Vec<(Id, String)> = statement(
        r#"SELECT w."photo", s."folder" FROM "within" w JOIN "source" s ON s."id" = w."source"
           WHERE w."photo" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))"#,
    )
    .bind(Json(photos.to_vec()))
    .rows()?;
    let mut asked: HashMap<String, bool> = HashMap::new();
    let mut open = HashSet::new();
    for (photo, folder) in rows {
        let is_open = match asked.get(&folder) {
            Some(known) => *known,
            None => {
                let answer = may_open(&folder)?;
                asked.insert(folder, answer);
                answer
            }
        };
        if is_open {
            open.insert(photo.get());
        }
    }
    Ok(open)
}

pub fn of(photos: &[(i64, String)]) -> Result<HashSet<i64>> {
    let ids: Vec<i64> = photos.iter().map(|(id, _)| *id).collect();
    let mut open = through_folders(&ids)?;
    let alone: Vec<&(i64, String)> = photos
        .iter()
        .filter(|(id, _)| !open.contains(id))
        .take(MOST_ALONE)
        .collect();
    for (id, file) in alone {
        if may_open(file)? {
            open.insert(*id);
        }
    }
    Ok(open)
}
