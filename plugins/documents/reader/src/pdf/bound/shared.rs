use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use hayro_interpret::hayro_syntax::object::{Dict, MaybeRef, Name, Object, ObjectIdentifier};
use hayro_interpret::hayro_syntax::xref::XRef;

use super::{Document, above_it};

const DEEPEST: usize = 20;
const TELLING: [&str; 5] = ["XObject", "Pattern", "Properties", "ExtGState", "Font"];

type Ids = HashSet<ObjectIdentifier>;

#[derive(Default)]
pub struct Shares {
    pages: Vec<Rc<Ids>>,
    many: HashMap<ObjectIdentifier, usize>,
}

impl Shares {
    pub fn of(source: &Document) -> Self {
        let mut known: HashMap<ObjectIdentifier, Rc<Ids>> = HashMap::new();
        let mut shares = Self::default();
        for page in source.0.pages().iter() {
            let value = above_it(page.raw(), "Resources");
            let to = match &value {
                Some(MaybeRef::Ref(to)) => Some(ObjectIdentifier::from(*to)),
                _ => None,
            };
            let ids = if let Some(ids) = to.and_then(|to| known.get(&to)) {
                Rc::clone(ids)
            } else {
                let held = match (to, value) {
                    (Some(to), _) => dict_of(source.0.xref(), to),
                    (_, Some(MaybeRef::NotRef(held))) => held.into_dict().unwrap_or_default(),
                    _ => Dict::default(),
                };
                let mut ids = Ids::new();
                gather(source.0.xref(), &held, &mut ids, 0);
                Rc::new(ids)
            };
            if let Some(to) = to {
                known.insert(to, Rc::clone(&ids));
            }
            for id in ids.iter() {
                *shares.many.entry(*id).or_default() += 1;
            }
            shares.pages.push(ids);
        }
        shares
    }

    pub fn left(&self, kept: &[usize]) -> Ids {
        if kept.len() == self.pages.len() {
            return Ids::new();
        }
        let mut inside: HashMap<ObjectIdentifier, usize> = HashMap::new();
        for ids in kept.iter().filter_map(|page| self.pages.get(*page)) {
            for id in ids.iter() {
                *inside.entry(*id).or_default() += 1;
            }
        }
        let is_left = |(id, many): &(ObjectIdentifier, usize)| self.many.get(id) > Some(many);
        let left = inside.into_iter().filter(is_left);
        left.map(|(id, _)| id).collect()
    }

    pub fn touches(&self, page: usize, left: &Ids) -> bool {
        let ids = self.pages.get(page);
        ids.is_some_and(|ids| ids.iter().any(|id| left.contains(id)))
    }
}

pub fn holds_any<'a>(xref: &'a XRef, held: &Dict<'a>, left: &Ids) -> bool {
    let mut ids = Ids::new();
    if !left.is_empty() {
        gather(xref, held, &mut ids, 0);
    }
    ids.iter().any(|id| left.contains(id))
}

fn is_telling<'a>(kind: &str, thing: &Dict<'a>) -> bool {
    match kind {
        "ExtGState" => thing.get::<Dict<'a>>("SMask").is_some(),
        "Font" => {
            let kind = thing.get::<Name<'a>>("Subtype");
            kind.is_some_and(|kind| kind.as_ref() == b"Type3")
        }
        _ => true,
    }
}

fn dict_of<'a>(xref: &'a XRef, id: ObjectIdentifier) -> Dict<'a> {
    match xref.get::<Object<'a>>(id) {
        Some(Object::Dict(dict)) => dict,
        Some(Object::Stream(stream)) => stream.dict().clone(),
        _ => Dict::default(),
    }
}

fn gather<'a>(xref: &'a XRef, held: &Dict<'a>, ids: &mut Ids, depth: usize) {
    if depth > DEEPEST {
        return;
    }
    for kind in TELLING {
        let things = held.get::<Dict<'a>>(kind).unwrap_or_default();
        for (_, thing) in things.entries() {
            let dict = match &thing {
                MaybeRef::Ref(to) if ids.contains(&(*to).into()) => continue,
                MaybeRef::Ref(to) => dict_of(xref, (*to).into()),
                MaybeRef::NotRef(Object::Dict(dict)) => dict.clone(),
                MaybeRef::NotRef(_) => continue,
            };
            if !is_telling(kind, &dict) {
                continue;
            }
            if let MaybeRef::Ref(to) = thing {
                ids.insert(to.into());
            } else if let Some(id) = held.obj_id() {
                ids.insert(id);
            }
            let mask = dict
                .get::<Dict<'a>>("SMask")
                .filter(|_| kind == "ExtGState");
            if let Some(mask) = mask
                && let Some(group) = mask.get_ref("G")
                && ids.insert(group.into())
                && let Some(more) = dict_of(xref, group.into()).get::<Dict<'a>>("Resources")
            {
                gather(xref, &more, ids, depth + 1);
            }
            if let Some(more) = dict.get::<Dict<'a>>("Resources") {
                gather(xref, &more, ids, depth + 1);
            }
        }
    }
}
