use std::collections::BTreeMap;

use gridcraft_engine::model::{LineInfo, Sheet, Style, StyleTable};
use office_bridge::read;
use office_bridge::together::Merged;
use office_bridge::together::tree::{change, changed};
use serde_json::{Map, Value};

use super::cells;
use super::fields::{apply, keyed, listed, merge, named, placed, plain, step, text};
use super::remarks::of_both;

macro_rules! fields {
    ($($name:ident $keep:ident,)*) => {
        fn steps_of(out: &mut Map<String, Value>, old: &Sheet, new: &Sheet) -> Result<(), String> {
            $(step(out, stringify!($name), &old.$name, &new.$name)?;)*
            Ok(())
        }

        fn apply_to(sheet: &mut Sheet, steps: &Value) -> Result<(), String> {
            $(if let Some(new) = apply(steps, stringify!($name), &sheet.$name, $keep)? {
                sheet.$name = new;
            })*
            Ok(())
        }

        fn merge_into(out: &mut Sheet, all: [&Sheet; 3]) -> Merged<()> {
            $(out.$name = merge(all.map(|one| &one.$name), $keep)?;)*
            Ok(())
        }
    };
}

fields! {
    name plain,
    default_col_width plain,
    default_row_height plain,
    merges plain,
    freeze plain,
    tab_color plain,
    visibility plain,
    show_gridlines plain,
    show_headings plain,
    show_formulas plain,
    show_zeros plain,
    show_outline_symbols plain,
    summary_below plain,
    summary_right plain,
    right_to_left plain,
    cond_formats plain,
    validations plain,
    tables listed,
    autofilter plain,
    charts listed,
    images listed,
    shapes listed,
    sparklines plain,
    slicers listed,
    controls listed,
    pivots listed,
    protection plain,
    edit_ranges plain,
    print plain,
}

type Lines = BTreeMap<u32, LineInfo>;

fn lines_said(lines: &Lines, table: &StyleTable) -> Result<Value, String> {
    let mut said = text(lines)?;
    for (at, line) in lines {
        if let Some(id) = line.style {
            said[at.to_string()]["style"] = text(table.get(id))?;
        }
    }
    Ok(said)
}

fn lines_heard(mut said: Value, table: &mut StyleTable) -> Result<Lines, String> {
    let lines = said.as_object_mut().ok_or("the lines are missing")?;
    for line in lines.values_mut() {
        if line["style"].is_object() {
            let id = table.intern(read::<Style>(&line["style"])?);
            line["style"] = text(&id)?;
        }
    }
    read(&said)
}

pub fn differing(
    (old, old_table): (&Sheet, &StyleTable),
    (new, new_table): (&Sheet, &StyleTable),
) -> Result<Map<String, Value>, String> {
    let mut out = Map::new();
    steps_of(&mut out, old, new)?;
    let maps = [
        (
            "comments",
            change(&text(&named(&old.comments))?, &text(&named(&new.comments))?),
        ),
        (
            "hyperlinks",
            change(
                &text(&named(&old.hyperlinks))?,
                &text(&named(&new.hyperlinks))?,
            ),
        ),
        (
            "rows",
            change(
                &lines_said(&old.rows, old_table)?,
                &lines_said(&new.rows, new_table)?,
            ),
        ),
        (
            "cols",
            change(
                &lines_said(&old.cols, old_table)?,
                &lines_said(&new.cols, new_table)?,
            ),
        ),
    ];
    for (name, step) in maps {
        out.extend(step.map(|step| (name.to_string(), step)));
    }
    if old.cell_pictures != new.cell_pictures {
        step(
            &mut out,
            "cell_pictures",
            &named(&old.cell_pictures),
            &named(&new.cell_pictures),
        )?;
    }
    Ok(out)
}

pub fn change_fields(
    sheet: &mut Sheet,
    steps: &Value,
    table: &mut StyleTable,
) -> Result<(), String> {
    apply_to(sheet, steps)?;
    if let Some(new) = apply(steps, "comments", &named(&sheet.comments), keyed)? {
        sheet.comments = placed(new);
    }
    if let Some(new) = apply(steps, "hyperlinks", &named(&sheet.hyperlinks), keyed)? {
        sheet.hyperlinks = placed(new);
    }
    if let Some(new) = apply(steps, "cell_pictures", &named(&sheet.cell_pictures), keyed)? {
        sheet.cell_pictures = placed(new);
    }
    for (name, lines) in [("rows", &mut sheet.rows), ("cols", &mut sheet.cols)] {
        if let Some(step) = steps.get(name) {
            let new = lines_heard(changed(&lines_said(lines, table)?, step)?, table)?;
            *lines = keyed(new, &[lines]);
        }
    }
    Ok(())
}

pub fn merged([base, theirs, mine]: [&Sheet; 3]) -> Merged<Sheet> {
    let all = [base, theirs, mine];
    let mut out = mine.clone();
    out.uid = theirs.uid;
    merge_into(&mut out, all)?;
    out.rows = merge(all.map(|one| &one.rows), keyed)?;
    out.cols = merge(all.map(|one| &one.cols), keyed)?;
    let comments = of_both(all.map(|one| named(&one.comments)));
    out.comments = placed(merge(comments.each_ref(), keyed)?);
    let links = all.map(|one| named(&one.hyperlinks));
    out.hyperlinks = placed(merge(links.each_ref(), keyed)?);
    if theirs.cell_pictures != base.cell_pictures {
        let pictures = all.map(|one| named(&one.cell_pictures));
        out.cell_pictures = placed(merge(pictures.each_ref(), keyed)?);
    }
    out.cells = cells::merge(all.map(|one| &one.cells));
    Ok(out)
}
