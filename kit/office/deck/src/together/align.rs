use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use deckcraft_engine::model::{MediaId, Presentation, Slide};
use office_bridge::together::line::cuts;

use super::apart::foreign;
use super::ids::{self, Kind};
use super::mark::look;
use super::names::seal;

fn kin(a: &Slide, b: &Slide) -> bool {
    let of = |slide: &Slide| -> HashSet<(u32, String)> {
        let each = slide.shapes.iter();
        each.map(|shape| (shape.id.0, shape.name.clone())).collect()
    };
    let (a, b) = (of(a), of(b));
    a.intersection(&b).count() * 2 >= a.len().max(b.len())
}

fn slides(read: &Presentation, base: &Presentation, mine: &Presentation) -> HashMap<u32, u32> {
    let looks = |document: &Presentation| -> Vec<u64> {
        document.slides.iter().map(|slide| look(slide)).collect()
    };
    let (old, new) = (looks(base), looks(read));
    let steps = cuts(&old, &new, u64::eq);
    let mut out = HashMap::new();
    let mut shift = (0, 0);
    let ends = (old.len()..old.len(), new.len()..new.len());
    let steps = steps.into_iter().map(|cut| (cut.old, cut.new));
    for (gone, added) in steps.chain([ends]) {
        for (a, b) in (shift.0..gone.start).zip(shift.1..added.start) {
            out.insert(read.slides[b].id.0, base.slides[a].id.0);
        }
        shift = (gone.end, added.end);
        let mut free: Vec<usize> = gone.collect();
        for at in added {
            let slide = &read.slides[at];
            let found = free.iter().position(|a| kin(&base.slides[*a], slide));
            if let Some(found) = found {
                out.insert(slide.id.0, base.slides[free.remove(found)].id.0);
            }
        }
    }
    let mut own: Vec<(u32, u64)> = mine
        .slides
        .iter()
        .filter(|slide| base.slide(slide.id).is_none())
        .map(|slide| (slide.id.0, look(slide)))
        .collect();
    for (slide, look) in read.slides.iter().zip(new) {
        if out.contains_key(&slide.id.0) {
            continue;
        }
        let same = own.iter().position(|(_, own)| *own == look);
        let id = same.map_or_else(foreign, |at| own.remove(at).0);
        out.insert(slide.id.0, id);
    }
    out
}

fn by_name(read: &[(u32, String)], base: &[(u32, String)]) -> HashMap<u32, u32> {
    let mut left = base.to_vec();
    let mut pair = |(at, (id, name)): (usize, &(u32, String))| {
        let near = base.get(at).filter(|one| one.1 == *name);
        let near = near.and_then(|near| left.iter().position(|one| one == near));
        let place = near.or_else(|| left.iter().position(|one| one.1 == *name));
        (*id, place.map_or_else(foreign, |at| left.remove(at).0))
    };
    read.iter().enumerate().map(&mut pair).collect()
}

type Named = Vec<(u32, String)>;

fn masters(document: &Presentation) -> Named {
    let each = document.masters.iter();
    each.map(|one| (one.id.0, one.name.clone())).collect()
}

fn layouts(document: &Presentation) -> Named {
    let each = document.masters.iter().flat_map(|one| &one.layouts);
    each.map(|one| (one.id.0, one.name.clone())).collect()
}

type Names = HashMap<(Kind, u32), u32>;

fn names(read: &Presentation, base: &Presentation, mine: &Presentation) -> Names {
    let mut out = Names::new();
    let mut add = |kind, found: HashMap<u32, u32>| {
        out.extend(found.into_iter().map(|(old, new)| ((kind, old), new)));
    };
    add(Kind::Slide, slides(read, base, mine));
    add(Kind::Master, by_name(&masters(read), &masters(base)));
    add(Kind::Layout, by_name(&layouts(read), &layouts(base)));
    let held: Vec<(u32, u32)> = base
        .media
        .iter()
        .chain(&mine.media)
        .map(|one| (seal(one), one.id.0))
        .collect();
    let same = |item| held.iter().find(|(seal, _)| *seal == item).map(|one| one.1);
    let media = read.media.iter();
    let media = media.map(|one| (one.id.0, same(seal(one)).unwrap_or_else(foreign)));
    add(Kind::Media, media.collect());
    let extra = [
        (&read.notes_master, &base.notes_master),
        (&read.handout_master, &base.handout_master),
    ];
    let extra = extra.into_iter().filter_map(|(old, new)| {
        let (old, new) = (old.as_ref()?, new.as_ref()?);
        Some((old.id.0, new.id.0))
    });
    add(Kind::Master, extra.collect());
    out
}

fn shared<T: PartialEq>(held: &mut Arc<T>, base: &[Arc<T>]) {
    if let Some(same) = base.iter().find(|one| *one == held) {
        *held = same.clone();
    }
}

pub fn aligned(read: &Presentation, base: &Presentation, mine: &Presentation) -> Presentation {
    let names = names(read, base, mine);
    let mut give = |kind, id: &mut u32| *id = names.get(&(kind, *id)).copied().unwrap_or(*id);
    let mut out = read.clone();
    out.next_id = read.next_id.max(base.next_id);
    ids::head(&mut out, &mut give);
    for item in &mut out.media {
        let mut id = item.id.0;
        give(Kind::Media, &mut id);
        item.id = MediaId(id);
    }
    for slide in &mut out.slides {
        ids::slide(Arc::make_mut(slide), &mut give);
        shared(slide, &base.slides);
    }
    for master in &mut out.masters {
        ids::master(Arc::make_mut(master), &mut give);
        shared(master, &base.masters);
    }
    out
}
