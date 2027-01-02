use acloud::prelude::*;

const FEW: usize = 12;
const MANY: usize = 200;
pub const MOST_LETTERS: i64 = 200_000;

fn pieces<T>(ids: &[i64], size: usize, ask: impl Fn(Vec<i64>) -> Result<Vec<T>>) -> Result<Vec<T>> {
    let mut all = Vec::new();
    for part in ids.chunks(size) {
        all.extend(ask(part.to_vec())?);
    }
    Ok(all)
}

pub fn by_few<T>(ids: &[i64], ask: impl Fn(Vec<i64>) -> Result<Vec<T>>) -> Result<Vec<T>> {
    pieces(ids, FEW, ask)
}

pub fn by_many<T>(ids: &[i64], ask: impl Fn(Vec<i64>) -> Result<Vec<T>>) -> Result<Vec<T>> {
    pieces(ids, MANY, ask)
}

pub fn until_empty<T>(
    first: i64,
    ask: impl Fn(i64) -> Result<Vec<T>>,
    at: impl Fn(&T) -> i64,
) -> Result<Vec<T>> {
    let mut all = Vec::new();
    let mut after = first;
    loop {
        let rows = ask(after)?;
        let Some(last) = rows.last() else {
            return Ok(all);
        };
        after = at(last);
        all.extend(rows);
    }
}
