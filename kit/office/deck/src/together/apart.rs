use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use deckcraft_engine::model::{Master, Presentation, Shape, Slide, walk};

use super::ids::{self, Kind};
use super::mark::Mark;

type Doc = Arc<Presentation>;
type Owned = BTreeMap<(Kind, u32, u32), Shape>;

const FOREIGN: u32 = 2_000_000_000;
const CLOSE: f64 = 0.01;

pub fn foreign() -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(FOREIGN);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

fn owned(document: &Presentation, beside: [&Presentation; 2]) -> Owned {
    let mut out = Owned::new();
    let mut add = |kind, owner, shapes: &[Shape]| {
        walk(shapes, &mut |shape, _| {
            out.insert((kind, owner, shape.id.0), shape.clone());
        });
    };
    let held = |slide: &Arc<Slide>| {
        let same = |one: &&Presentation| one.slides.iter().any(|other| Arc::ptr_eq(other, slide));
        beside.iter().all(same)
    };
    for slide in document.slides.iter().filter(|slide| !held(slide)) {
        add(Kind::Slide, slide.id.0, &slide.shapes);
    }
    let known = |master: &Arc<Master>| {
        let same = |one: &&Presentation| one.masters.iter().any(|other| Arc::ptr_eq(other, master));
        beside.iter().all(same)
    };
    for master in document.masters.iter().filter(|master| !known(master)) {
        add(Kind::Master, master.id.0, &master.shapes);
        for layout in &master.layouts {
            add(Kind::Layout, layout.id.0, &layout.shapes);
        }
    }
    out
}

fn alike(a: &Shape, b: &Shape) -> bool {
    let near = match (&a.xfrm, &b.xfrm) {
        (Some(a), Some(b)) => [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)]
            .iter()
            .all(|(a, b)| (a - b).abs() < CLOSE),
        (None, None) => true,
        _ => false,
    };
    let sign = |shape: &Shape| {
        let mut mark = Mark::default();
        mark.shapes(std::slice::from_ref(shape));
        mark.done()
    };
    near && a.name == b.name && a.geom == b.geom && sign(a) == sign(b)
}

pub struct Apart(HashMap<(Kind, u32, u32), u32>, u32);

impl Apart {
    pub fn of(base: &Doc, theirs: &Doc, mine: &Doc) -> Option<Self> {
        if Arc::ptr_eq(base, mine) {
            return None;
        }
        let known = owned(base, [theirs, mine]);
        let added = owned(theirs, [base, mine]);
        let own = owned(mine, [base, theirs]);
        let mut next = theirs.next_id.max(mine.next_id);
        let mut moved = HashMap::new();
        for (name, shape) in own {
            let other = added.get(&name).filter(|_| !known.contains_key(&name));
            if other.is_some_and(|other| !alike(other, &shape)) {
                next += 1;
                moved.insert(name, next);
            }
        }
        (!moved.is_empty()).then_some(Self(moved, next))
    }

    pub fn moved(&self, document: &Doc) -> Doc {
        let mut out = (**document).clone();
        out.next_id = out.next_id.max(self.1);
        let owners: HashSet<_> = self.0.keys().map(|(kind, id, _)| (*kind, *id)).collect();
        let give = |owner: (Kind, u32), kind: Kind, id: &mut u32| {
            if kind == Kind::Shape
                && let Some(new) = self.0.get(&(owner.0, owner.1, *id))
            {
                *id = *new;
            }
        };
        for slide in &mut out.slides {
            let owner = (Kind::Slide, slide.id.0);
            if owners.contains(&owner) {
                ids::slide(Arc::make_mut(slide), &mut |kind, id| give(owner, kind, id));
            }
        }
        for master in &mut out.masters {
            let own = (Kind::Master, master.id.0);
            let layouts = master.layouts.iter().map(|one| (Kind::Layout, one.id.0));
            if !layouts.chain([own]).any(|owner| owners.contains(&owner)) {
                continue;
            }
            let master = Arc::make_mut(master);
            ids::shapes(&mut master.shapes, &mut |kind, id| give(own, kind, id));
            for layout in &mut master.layouts {
                let owner = (Kind::Layout, layout.id.0);
                ids::shapes(&mut layout.shapes, &mut |kind, id| give(owner, kind, id));
            }
        }
        Arc::new(out)
    }
}
