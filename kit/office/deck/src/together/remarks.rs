use std::collections::{BTreeMap, HashMap};

use deckcraft_engine::model::Comment;
use office_bridge::together::Merged;

use super::merge::{order, present};

type Name<'a> = (&'a str, &'a str, &'a str, [u64; 2], usize);

fn names(list: &[Comment]) -> Vec<Name<'_>> {
    let mut times = HashMap::new();
    list.iter()
        .map(|one| {
            let said = (&*one.author, &*one.date, &*one.text);
            let place = [one.x, one.y].map(f64::to_bits);
            let nth: &mut usize = times.entry((said, place)).or_default();
            *nth += 1;
            (said.0, said.1, said.2, place, *nth)
        })
        .collect()
}

fn merge_one(base: &Comment, theirs: &Comment, mine: &Comment) -> Merged<Comment> {
    let mut out = theirs.clone();
    if mine.resolved != base.resolved {
        out.resolved = mine.resolved;
    }
    out.replies = merge_remarks([&base.replies, &theirs.replies, &mine.replies])?;
    Ok(out)
}

pub fn merge_remarks(all: [&[Comment]; 3]) -> Merged<Vec<Comment>> {
    let mut numbers = HashMap::new();
    let lists = all.map(|list| {
        let number = |name| {
            let next = u32::try_from(numbers.len()).unwrap_or(u32::MAX);
            *numbers.entry(name).or_insert(next)
        };
        names(list).into_iter().map(number).collect::<Vec<_>>()
    });
    let mut found = BTreeMap::new();
    for number in lists.iter().flatten() {
        let held = [0, 1, 2].map(|at| {
            let place = lists[at].iter().position(|one| one == number);
            place.map(|place| &all[at][place])
        });
        if let Some(one) = present(held, merge_one)? {
            found.insert(*number, one);
        }
    }
    let line = order([&lists[0], &lists[1], &lists[2]], |number| {
        found.contains_key(&number)
    });
    Ok(line.iter().filter_map(|at| found.remove(at)).collect())
}
