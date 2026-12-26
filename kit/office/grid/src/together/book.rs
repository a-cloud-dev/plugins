use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use gridcraft_engine::model::{DefinedName, Sheet, Workbook};
use office_bridge::together::tree::change as difference;
use office_bridge::together::weave::merged;
use office_bridge::together::{Clash, Merged};
use serde_json::{Map, Value, json};

use super::cells::{self, Palette, painted};
use super::fields::{self, apply, keyed, plain, step, text};
use super::lines::{Lines, between};
use super::sheets;
use super::styles::onto;

type Book = Arc<Workbook>;

macro_rules! fields {
    ($($name:ident,)*) => {
        fn steps_of(out: &mut Map<String, Value>, old: &Workbook, new: &Workbook) -> Result<(), String> {
            $(step(out, stringify!($name), &old.$name, &new.$name)?;)*
            Ok(())
        }

        fn apply_to(book: &mut Workbook, steps: &Value) -> Result<(), String> {
            $(if let Some(new) = apply(steps, stringify!($name), &book.$name, plain)? {
                book.$name = new;
            })*
            Ok(())
        }

        fn merge_into(out: &mut Workbook, all: [&Book; 3]) -> Merged<()> {
            $(out.$name = fields::merge(all.map(|one| &one.$name), plain)?;)*
            Ok(())
        }
    };
}

fields! {
    theme,
    date_system,
    calc,
    show_objects,
    remove_personal_info,
    props,
    protected_structure,
    structure_password,
    write_reservation,
    cell_styles,
    phonetics,
}

type Names = BTreeMap<String, DefinedName>;

fn names(book: &Workbook) -> Names {
    let one = |name: &DefinedName| {
        let sheet = name.scope.and_then(|at| book.sheet(at));
        let sheet = sheet.map_or("", |sheet| &sheet.name);
        let bare = DefinedName {
            scope: None,
            ..name.clone()
        };
        (format!("{sheet}!{}", name.name.to_lowercase()), bare)
    };
    book.names.iter().map(one).collect()
}

fn put_names(book: &mut Workbook, new: Names) {
    if names(book) == new {
        return;
    }
    let one = |(key, name): (String, DefinedName)| {
        let sheet = key.rsplit_once('!').map_or("", |(sheet, _)| sheet);
        let scope = book.sheet_index(sheet);
        (sheet.is_empty() || scope.is_some()).then_some(DefinedName { scope, ..name })
    };
    let list: Vec<DefinedName> = new.into_iter().filter_map(one).collect();
    *book.names_mut() = list;
}

pub fn pairs(old: &Workbook, new: &Workbook) -> Vec<Option<usize>> {
    let known = |sheet: &Arc<Sheet>| {
        old.sheets
            .iter()
            .position(|one| one.uid.get() == sheet.uid.get())
    };
    let mut found: Vec<_> = new.sheets.iter().map(known).collect();
    for (at, sheet) in new.sheets.iter().enumerate() {
        if found[at].is_none() {
            let named = old.sheet_index(&sheet.name);
            found[at] = named.filter(|named| !found.contains(&Some(*named)));
        }
    }
    found
}

fn unlike(old: &Workbook, new: &Workbook, pairs: &[Option<usize>]) -> usize {
    let one = |(at, sheet): (usize, &Arc<Sheet>)| {
        let old = old.sheet(pairs[at]?)?;
        Some(cells::differing(&old.cells, &sheet.cells).len())
    };
    new.sheets.iter().enumerate().filter_map(one).sum()
}

fn lines_of(old: &Book, new: &Book, pairs: &[Option<usize>]) -> Vec<(usize, Lines)> {
    let one = |(at, sheet): (usize, &Arc<Sheet>)| {
        let held = old.sheets.get(pairs[at]?)?;
        let lines = (!Arc::ptr_eq(held, sheet)).then(|| between(held, sheet))??;
        Some((pairs[at]?, lines))
    };
    new.sheets.iter().enumerate().filter_map(one).collect()
}

fn shifted(book: &Book, lines: &[(usize, Lines)]) -> Result<Book, String> {
    let step = |book: Book, (at, lines): &(usize, Lines)| lines.moved(&book, *at);
    lines.iter().try_fold(book.clone(), step)
}

pub fn proven(old: &Book, new: &Book, pairs: &[Option<usize>]) -> (Book, Vec<(usize, Lines)>) {
    let lines = lines_of(old, new, pairs);
    if lines.is_empty() {
        return (old.clone(), lines);
    }
    match shifted(old, &lines) {
        Ok(was) if unlike(&was, new, pairs) < unlike(old, new, pairs) => (was, lines),
        _ => (old.clone(), Vec::new()),
    }
}

pub fn followed(old: &Book, new: &Book) -> Option<Lines> {
    let active = old.active_sheet();
    let new = onto(new, &old.styles);
    let (_, lines) = proven(old, &new, &pairs(old, &new));
    let found = lines.into_iter().find(|(at, _)| *at == active);
    found.map(|(_, lines)| lines)
}

pub fn change(old: &Book, new: &Book) -> Result<Option<Value>, String> {
    if Arc::ptr_eq(old, new) {
        return Ok(None);
    }
    let new = onto(new, &old.styles);
    let pairs = pairs(old, &new);
    let (was, lines) = proven(old, &new, &pairs);
    let was = onto(&was, &new.styles);
    let new = onto(&new, &was.styles);
    let empty = Sheet::new("");
    let mut list = Vec::new();
    let mut same = lines.is_empty() && pairs.len() == old.sheets.len();
    for (at, sheet) in new.sheets.iter().enumerate() {
        let from = pairs[at];
        same &= from == Some(at);
        let held = from.and_then(|from| was.sheets.get(from));
        if held.is_some_and(|held| Arc::ptr_eq(held, sheet)) {
            list.push(json!({ "at": from }));
            continue;
        }
        let held = held.map_or(&empty, |held| held);
        let mut palette = Palette::default();
        let cells = cells::written(&held.cells, &sheet.cells, &new.styles, &mut palette)?;
        let fields = sheets::differing((held, &was.styles), (sheet, &new.styles))?;
        same &= cells.is_empty() && fields.is_empty();
        list.push(
            json!({ "at": from, "styles": palette.styles, "cells": cells, "fields": fields }),
        );
    }
    let mut fields = Map::new();
    steps_of(&mut fields, &was, &new)?;
    let named = difference(&text(&names(&was))?, &text(&names(&new))?);
    fields.extend(named.map(|step| ("names".to_string(), step)));
    if same && fields.is_empty() {
        return Ok(None);
    }
    let lines: Vec<Value> = lines
        .iter()
        .map(|(at, lines)| json!([at, lines.said()]))
        .collect();
    Ok(Some(
        json!({ "lines": lines, "sheets": list, "fields": fields }),
    ))
}

fn place(value: &Value) -> Option<usize> {
    value.as_u64().and_then(|at| usize::try_from(at).ok())
}

pub fn changed(old: &Book, step: &Value) -> Result<Book, String> {
    let lines = step["lines"].as_array().ok_or("the lines are missing")?;
    let lines: Result<Vec<(usize, Lines)>, String> = lines
        .iter()
        .map(|one| {
            Ok((
                place(&one[0]).ok_or("a sheet is missing")?,
                Lines::heard(&one[1])?,
            ))
        })
        .collect();
    let was = shifted(old, &lines?)?;
    let mut out = Workbook::clone(&was);
    let known = names(&was);
    let mut list = Vec::new();
    for one in step["sheets"].as_array().ok_or("the sheets are missing")? {
        let mut sheet = match place(&one["at"]) {
            Some(at) => was.sheets.get(at).ok_or("a sheet is missing")?.clone(),
            None => Arc::new(Sheet::new("")),
        };
        if one.get("cells").is_some() {
            let styles = painted(&one["styles"], &mut out.styles)?;
            let held = Arc::make_mut(&mut sheet);
            cells::write(&mut held.cells, &one["cells"], &styles)?;
            sheets::change_fields(held, &one["fields"], &mut out.styles)?;
        }
        list.push(sheet);
    }
    out.sheets = list;
    apply_to(&mut out, &step["fields"])?;
    let new = apply(&step["fields"], "names", &known, keyed)?;
    put_names(&mut out, new.unwrap_or(known));
    Ok(Arc::new(out))
}

struct Sides {
    base: Book,
    theirs: Book,
    mine: Book,
}

fn level(sides: &Sides) -> Result<Sides, String> {
    let Sides { base, theirs, mine } = sides;
    let (of_them, of_me) = (pairs(base, theirs), pairs(base, mine));
    let (was, them) = proven(base, theirs, &of_them);
    let (_, me) = proven(base, mine, &of_me);
    let mut out = Sides {
        base: was,
        theirs: theirs.clone(),
        mine: mine.clone(),
    };
    for (at, lines) in &them {
        let own = me.iter().find(|(own, _)| own == at);
        let lines = own.map_or(lines.clone(), |(_, own)| lines.past(own, false));
        if let Some(at) = of_me.iter().position(|one| *one == Some(*at)) {
            out.mine = lines.moved(&out.mine, at)?;
        }
    }
    for (at, lines) in &me {
        let other = them.iter().find(|(other, _)| other == at);
        let lines = other.map_or(lines.clone(), |(_, other)| lines.past(other, true));
        out.base = lines.moved(&out.base, *at)?;
        if let Some(at) = of_them.iter().position(|one| *one == Some(*at)) {
            out.theirs = lines.moved(&out.theirs, at)?;
        }
    }
    Ok(out)
}

fn untouched(old: &Arc<Sheet>, new: &Arc<Sheet>, book: &Workbook) -> bool {
    Arc::ptr_eq(old, new)
        || cells::differing(&old.cells, &new.cells).is_empty()
            && sheets::differing((old, &book.styles), (new, &book.styles))
                .is_ok_and(|fields| fields.is_empty())
}

type Trio<'a> = [Option<&'a Arc<Sheet>>; 3];

fn one_sheet(all: Trio, book: &Workbook) -> Merged<Option<Arc<Sheet>>> {
    let kept = |old, new| (!untouched(old, new, book)).then(|| new.clone());
    Ok(match all {
        [Some(base), Some(theirs), Some(mine)] if Arc::ptr_eq(base, theirs) => {
            let mut out = mine.clone();
            if out.uid.get() != theirs.uid.get() {
                Arc::make_mut(&mut out).uid = theirs.uid;
            }
            Some(out)
        }
        [Some(base), Some(theirs), Some(mine)] => {
            Some(Arc::new(sheets::merged([base, theirs, mine])?))
        }
        [Some(base), Some(one), None] | [Some(base), None, Some(one)] => kept(base, one),
        [None, Some(theirs), Some(mine)] => {
            let base = Sheet::new("");
            Some(Arc::new(sheets::merged([&base, theirs, mine])?))
        }
        [None, one, other] => one.or(other).cloned(),
        [Some(_), None, None] => None,
    })
}

fn known_as(base: &Workbook, theirs: &Workbook, mine: &Workbook) -> [Vec<usize>; 3] {
    let first = base.sheets.len();
    let of_them = pairs(base, theirs);
    let of_me = pairs(base, mine);
    let with_them = pairs(theirs, mine);
    let them: Vec<usize> = of_them
        .iter()
        .enumerate()
        .map(|(at, known)| known.unwrap_or(first + at))
        .collect();
    let own = first + theirs.sheets.len();
    let me = of_me.iter().enumerate().map(|(at, known)| {
        let shared = with_them[at].filter(|other| of_them[*other].is_none());
        known.unwrap_or_else(|| shared.map_or(own + at, |other| first + other))
    });
    [(0..first).collect(), them, me.collect()]
}

pub fn merge(base: &Book, theirs: &Book, mine: &Book) -> Merged<Book> {
    if Arc::ptr_eq(base, theirs) {
        return Ok(mine.clone());
    }
    let sides = |table: &Book| Sides {
        base: onto(base, &table.styles),
        theirs: theirs.clone(),
        mine: onto(mine, &table.styles),
    };
    let plain = sides(theirs);
    let level = level(&plain).unwrap_or(plain);
    let theirs = level.theirs;
    let base = onto(&level.base, &theirs.styles);
    let mine = onto(&level.mine, &theirs.styles);
    let ids = known_as(&base, &theirs, &mine);
    let order = merged([&ids[0], &ids[1], &ids[2]], usize::eq, |_, theirs, mine| {
        [theirs, mine].concat()
    });
    let mut out = Workbook::clone(&mine);
    let mut sheets: Vec<Arc<Sheet>> = Vec::new();
    let mut done = Vec::new();
    let mut active = 0;
    for id in order.iter().chain(&ids[1]).chain(&ids[2]) {
        if done.contains(id) {
            continue;
        }
        done.push(*id);
        let held = |ids: &[usize]| ids.iter().position(|one| one == id);
        let trio = [
            held(&ids[0]).and_then(|at| base.sheets.get(at)),
            held(&ids[1]).and_then(|at| theirs.sheets.get(at)),
            held(&ids[2]).and_then(|at| mine.sheets.get(at)),
        ];
        if let Some(sheet) = one_sheet(trio, &out)? {
            if held(&ids[2]) == Some(mine.active_sheet()) {
                active = sheets.len();
            }
            sheets.push(sheet);
        }
    }
    if sheets.is_empty() {
        return Err(Clash("sheets".into()));
    }
    out.sheets = sheets;
    merge_into(&mut out, [&base, &theirs, &mine])?;
    let all = [&base, &theirs, &mine].map(|book| names(book));
    put_names(&mut out, fields::merge(all.each_ref(), keyed)?);
    out.set_active_sheet(active);
    Ok(Arc::new(out))
}

pub fn mark(book: &Workbook) -> u64 {
    let mut mark = DefaultHasher::new();
    for sheet in &book.sheets {
        sheet.name.hash(&mut mark);
        [
            sheet.cells.len(),
            sheet.merges.len(),
            sheet.tables.len(),
            sheet.charts.len(),
            sheet.images.len(),
            sheet.shapes.len(),
            sheet.comments.len(),
            sheet.cond_formats.len(),
            sheet.validations.len(),
        ]
        .hash(&mut mark);
    }
    book.names.len().hash(&mut mark);
    mark.finish()
}
