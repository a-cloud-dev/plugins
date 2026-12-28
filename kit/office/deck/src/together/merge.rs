use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use deckcraft_engine::model::{LayoutId, Master, Presentation, Section, Slide};
use office_bridge::together::Merged;
use office_bridge::together::tree::merge_as_by;
use office_bridge::together::weave::merged;

use super::ids::{head_of, with_head};
use super::remarks::merge_remarks;
use super::shapes::{merge_shapes, swept};
use super::texts::SPECIAL;

pub fn order([base, theirs, mine]: [&[u32]; 3], alive: impl Fn(u32) -> bool) -> Vec<u32> {
    let woven = merged([base, theirs, mine], u32::eq, |_, b, c| [b, c].concat());
    let mut seen = HashSet::new();
    let mut out: Vec<u32> = woven
        .into_iter()
        .filter(|id| alive(*id) && seen.insert(*id))
        .collect();
    for list in [theirs, mine] {
        for (at, id) in list.iter().enumerate() {
            if !alive(*id) || !seen.insert(*id) {
                continue;
            }
            let before = list[..at].iter().rev();
            let place = before.filter_map(|one| out.iter().position(|held| held == one));
            let place = place.map(|place| place + 1).next().unwrap_or(0);
            out.insert(place, *id);
        }
    }
    out
}

pub fn present<T: Clone + PartialEq>(
    [base, theirs, mine]: [Option<&T>; 3],
    one: impl Fn(&T, &T, &T) -> Merged<T>,
) -> Merged<Option<T>> {
    Ok(match (base, theirs, mine) {
        (base, Some(theirs), Some(mine)) => Some(one(base.unwrap_or(theirs), theirs, mine)?),
        (None, one, other) => one.or(other).cloned(),
        (Some(base), one, other) => one.or(other).filter(|held| *held != base).cloned(),
    })
}

fn each<T: PartialEq>(
    all: [&[Arc<T>]; 3],
    id: fn(&T) -> u32,
    one: fn(&T, &T, &T) -> Merged<T>,
) -> Merged<Vec<Arc<T>>> {
    let named = all.map(|list| {
        let named = list.iter().map(|held| (id(held), held));
        named.collect::<HashMap<_, _>>()
    });
    let lists = all.map(|list| list.iter().map(|held| id(held)).collect::<Vec<_>>());
    let step = |base: &Arc<T>, theirs: &Arc<T>, mine: &Arc<T>| {
        if Arc::ptr_eq(base, mine) || Arc::ptr_eq(theirs, mine) || mine == base {
            return Ok(theirs.clone());
        }
        if Arc::ptr_eq(base, theirs) || theirs == base {
            return Ok(mine.clone());
        }
        one(base, theirs, mine).map(Arc::new)
    };
    let mut found = BTreeMap::new();
    for name in lists.iter().flatten() {
        if !found.contains_key(name) {
            let held = [0, 1, 2].map(|at: usize| named[at].get(name).copied());
            found.insert(*name, present(held, step)?);
        }
    }
    let alive = |name| found.get(&name).is_some_and(Option::is_some);
    let line = order([&lists[0], &lists[1], &lists[2]], alive);
    let mut take = |name| found.get_mut(&name).and_then(Option::take);
    Ok(line.into_iter().filter_map(&mut take).collect())
}

fn merge_slide(base: &Slide, theirs: &Slide, mine: &Slide) -> Merged<Slide> {
    let shapes = merge_shapes([&base.shapes, &theirs.shapes, &mine.shapes])?;
    let bare = |slide: &Slide| Slide {
        shapes: Vec::new(),
        comments: Vec::new(),
        ..slide.clone()
    };
    let rest = merge_as_by(&bare(base), &bare(theirs), &bare(mine), SPECIAL)?;
    let comments = merge_remarks([&base.comments, &theirs.comments, &mine.comments])?;
    Ok(swept(Slide {
        shapes,
        comments,
        ..rest
    }))
}

fn merge_master(base: &Master, theirs: &Master, mine: &Master) -> Merged<Master> {
    merge_as_by(base, theirs, mine, SPECIAL)
}

fn sections(document: &mut Presentation) {
    if document.sections.is_empty() {
        return;
    }
    let held = |sections: &[Section], id| sections.iter().position(|one| one.slides.contains(&id));
    let mut kept: Vec<Section> = document.sections.clone();
    kept.iter_mut().for_each(|one| one.slides.clear());
    let mut now = 0;
    for slide in &document.slides {
        now = held(&document.sections, slide.id).unwrap_or(now).max(now);
        if let Some(section) = kept.get_mut(now) {
            section.slides.push(slide.id);
        }
    }
    document.sections = kept;
}

fn repaired(mut document: Presentation) -> Presentation {
    sections(&mut document);
    let known: HashSet<LayoutId> = document
        .masters
        .iter()
        .flat_map(|master| master.layouts.iter().map(|layout| layout.id))
        .collect();
    let first = document
        .masters
        .iter()
        .find_map(|master| master.layouts.first());
    let first = first.map(|layout| layout.id);
    for slide in &mut document.slides {
        if let (false, Some(first)) = (known.contains(&slide.layout), first) {
            Arc::make_mut(slide).layout = first;
        }
    }
    document
}

type Doc = Arc<Presentation>;

pub fn merge(base: &Doc, theirs: &Doc, mine: &Doc) -> Merged<Doc> {
    let next = theirs.next_id.max(mine.next_id);
    let raised = |document: &Doc| {
        let mut document = document.clone();
        if document.next_id != next {
            Arc::make_mut(&mut document).next_id = next;
        }
        document
    };
    if Arc::ptr_eq(base, mine) {
        return Ok(raised(theirs));
    }
    if Arc::ptr_eq(base, theirs) {
        return Ok(raised(mine));
    }
    let all = [base, theirs, mine];
    let [a, b, c] = all.map(|document| head_of(document));
    let mut media = theirs.media.clone();
    let own = mine.media.iter();
    media.extend(own.filter(|item| theirs.media(item.id).is_none()).cloned());
    let held = Presentation {
        slides: each(
            all.map(|one| one.slides.as_slice()),
            |one| one.id.0,
            merge_slide,
        )?,
        masters: each(
            all.map(|one| one.masters.as_slice()),
            |one| one.id.0,
            merge_master,
        )?,
        media,
        next_id: next,
        ..head_of(mine)
    };
    let head = merge_as_by(&a, &b, &c, SPECIAL)?;
    Ok(Arc::new(repaired(with_head(head, &held))))
}
