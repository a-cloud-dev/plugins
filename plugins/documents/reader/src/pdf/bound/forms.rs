use std::collections::HashSet;

use hayro_interpret::hayro_syntax::object::{Array, Dict, MaybeRef, ObjRef, Object};
use hayro_interpret::hayro_syntax::page::Page;

const DEEPEST: usize = 32;

pub fn fields<'a>(form: &Dict<'a>, pages: &[&Page<'a>]) -> Vec<MaybeRef<Object<'a>>> {
    let mut shown = HashSet::new();
    for page in pages {
        let Some(all) = page.raw().get::<Array<'a>>("Annots") else {
            continue;
        };
        shown.extend(all.raw_iter().filter_map(|one| one.as_obj_ref()));
    }
    let Some(all) = form.get::<Array<'a>>("Fields") else {
        return Vec::new();
    };
    let kept = all.raw_iter().zip(all.iter::<Object<'a>>());
    kept.filter(|(one, field)| is_shown(&shown, (one.as_obj_ref(), field), 0))
        .map(|(one, _)| one)
        .collect()
}

fn is_shown(
    shown: &HashSet<ObjRef>,
    (at, field): (Option<ObjRef>, &Object<'_>),
    depth: usize,
) -> bool {
    if at.is_some_and(|at| shown.contains(&at)) {
        return true;
    }
    let Object::Dict(field) = field else {
        return false;
    };
    let Some(kids) = field.get::<Array<'_>>("Kids") else {
        return false;
    };
    depth < DEEPEST
        && kids
            .raw_iter()
            .zip(kids.iter::<Object<'_>>())
            .any(|(one, kid)| is_shown(shown, (one.as_obj_ref(), &kid), depth + 1))
}
