use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::formula::{Expr, SheetSel, parse, quote_sheet};
use gridcraft_engine::model::{Chart, Series};

type Block = [u32; 4];

struct Line {
    name: Block,
    values: Block,
    categories: Option<Block>,
}

fn block(formula: &str, on: &mut Option<String>) -> Option<Block> {
    let Ok(Expr::Ref(held)) = parse(formula) else {
        return None;
    };
    let SheetSel::Named(sheet) = &held.sheet else {
        return None;
    };
    if on.get_or_insert_with(|| sheet.clone()) != sheet {
        return None;
    }
    let range = held.range();
    let (start, end) = (range.start, range.end);
    Some([start.row, start.col, end.row, end.col])
}

fn turned([top, left, bottom, right]: Block) -> Block {
    [left, top, right, bottom]
}

fn line(series: &Series, on: &mut Option<String>) -> Option<Line> {
    let categories = match &series.categories {
        Some(formula) => Some(block(formula, on)?),
        None => None,
    };
    Some(Line {
        name: block(series.name.as_ref()?, on)?,
        values: block(&series.values, on)?,
        categories,
    })
}

fn joined(lines: &[Line]) -> Option<Block> {
    let first = lines.first()?;
    let [top, left, bottom, _] = first.values;
    let head = top.checked_sub(1)?;
    let mut right = left;
    for (column, line) in (left..).zip(lines) {
        let fits = line.values == [top, column, bottom, column]
            && line.name == [head, column, head, column]
            && line.categories == first.categories;
        if !fits {
            return None;
        }
        right = column;
    }
    let left = match first.categories {
        Some([from, start, to, end]) if [from, to, end + 1] == [top, bottom, left] => start,
        Some(_) => return None,
        None => left,
    };
    Some([head, left, bottom, right])
}

pub fn found(chart: &mut Chart) {
    if chart.source.is_some() {
        return;
    }
    let mut on = None;
    let lines = chart.series.iter().map(|series| line(series, &mut on));
    let Some(lines) = lines.collect::<Option<Vec<_>>>() else {
        return;
    };
    let across = lines.iter().map(|line| Line {
        name: turned(line.name),
        values: turned(line.values),
        categories: line.categories.map(turned),
    });
    let across: Vec<_> = across.collect();
    let by_rows = joined(&lines).is_none();
    let block = joined(&lines).or_else(|| joined(&across).map(turned));
    let (Some([top, left, bottom, right]), Some(sheet)) = (block, on) else {
        return;
    };
    let range = RangeRef::new(CellRef::new(top, left), CellRef::new(bottom, right));
    chart.source = Some(format!("{}!{}", quote_sheet(&sheet), range.a1()));
    chart.by_rows = by_rows;
}
