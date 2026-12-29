use std::collections::HashSet;

use acloud::files;
use acloud::prelude::*;

use crate::walking;

fn may_open(file: &str) -> Result<bool> {
    match files::get(file) {
        Ok(_) => Ok(true),
        Err(error) if walking::is_gone(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

pub fn first<T>(all: Vec<T>, file: impl Fn(&T) -> &str, most: usize) -> Result<Vec<T>> {
    let mut open = Vec::new();
    for one in all {
        if open.len() >= most {
            break;
        }
        if may_open(file(&one))? {
            open.push(one);
        }
    }
    Ok(open)
}

pub fn of(photos: &[(i64, String)]) -> Result<HashSet<i64>> {
    let open = first(photos.iter().collect(), |(_, file)| file, photos.len())?;
    Ok(open.into_iter().map(|(id, _)| *id).collect())
}
