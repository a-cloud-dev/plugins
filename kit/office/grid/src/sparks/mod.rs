mod draw;
mod looks;
pub(crate) mod parts;

use std::sync::Arc;

use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::formula::quote_sheet;
use gridcraft_engine::model::{Color, Sheet, Sparkline, SparklineGroup, SparklineKind, Theme};
use serde_json::{Value as Json, json};

use crate::Editor;
pub(crate) use draw::sparkline;
pub(crate) use looks::Looks;
use looks::{POINTS, free, grouped, is_on, key};

pub const COMMANDS: [&str; 3] = [INSERT, CHANGE, CLEAR];

const INSERT: &str = "insert.sparkline";
const CHANGE: &str = "sparkline.change";
const CLEAR: &str = "sparkline.clear";
const PROTECTED: &str = "The sheet is protected";
const NO_AREA: &str = "Reference isn't valid";
const NO_MATCH: &str = "The place for the sparklines does not fit the data";
const MOST: usize = 10_000;

#[derive(Clone, Copy)]
struct Shape {
    kind: SparklineKind,
    color: Color,
    markers: bool,
    group: Option<SparklineGroup>,
}

impl Shape {
    const NEW: Self = Self {
        kind: SparklineKind::Line,
        color: Color::Theme(4, 0),
        markers: false,
        group: None,
    };

    fn of(line: &Sparkline) -> Self {
        Self {
            kind: line.kind,
            color: line.color,
            markers: line.markers,
            group: line.group,
        }
    }

    fn told(self, params: &Json) -> Self {
        let color = params["color"].as_str().and_then(Color::from_hex);
        Self {
            kind: params["type"].as_str().map_or(self.kind, kind),
            color: color.unwrap_or(self.color),
            markers: params["markers"].as_bool().unwrap_or(self.markers),
            group: self.group,
        }
    }

    fn pointed(self, params: &Json, own: usize) -> Self {
        let (held, points) = self.group.map_or((own, 0), looks::split);
        let all = POINTS.iter().enumerate();
        let now = all.fold(points, |now, (at, name)| match params[*name].as_bool() {
            Some(true) => now | 1 << at,
            Some(false) => now & !(1 << at),
            None => now,
        });
        let group = (now != points).then(|| grouped(self.group, held, now));
        Self {
            group: group.or(self.group),
            ..self
        }
    }
}

fn kind(name: &str) -> SparklineKind {
    match name {
        "column" => SparklineKind::Column,
        "winLoss" => SparklineKind::WinLoss,
        _ => SparklineKind::Line,
    }
}

fn named(kind: SparklineKind) -> &'static str {
    match kind {
        SparklineKind::Column => "column",
        SparklineKind::WinLoss => "winLoss",
        SparklineKind::Line => "line",
    }
}

fn split<'a>(sheet: &Sheet, text: &'a str) -> Option<(&'a str, RangeRef)> {
    let (prefix, area) = text
        .rfind('!')
        .map_or(("", text), |at| text.split_at(at + 1));
    let area = area.trim_start_matches('!').replace('$', "");
    let own = [format!("{}!", sheet.name), quote_sheet(&sheet.name) + "!"];
    let is_own = own.iter().any(|own| own == prefix);
    let prefix = if is_own { "" } else { prefix };
    Some((prefix, RangeRef::parse(&area)?))
}

fn pairs(data: RangeRef, place: RangeRef) -> Option<Vec<(CellRef, RangeRef)>> {
    let (rows, columns) = (
        place.start.row..=place.end.row,
        place.start.col..=place.end.col,
    );
    let (tall, wide) = (rows.clone().count(), columns.clone().count());
    let (data_rows, data_columns) = (
        (data.start.row..=data.end.row).count(),
        (data.start.col..=data.end.col).count(),
    );
    let count = tall.max(wide);
    if tall > 1 && wide > 1 || count > MOST {
        return None;
    }
    if count == 1 {
        return Some(vec![(place.start, data)]);
    }
    let by_rows = data_rows == count && (tall > 1 || data_columns != count);
    if !by_rows && data_columns != count {
        return None;
    }
    let cells = rows.flat_map(|row| columns.clone().map(move |col| CellRef { row, col }));
    let parts = (0u32..).zip(cells).map(|(step, cell)| {
        let mut part = data;
        if by_rows {
            part.start.row += step;
            part.end.row = part.start.row;
        } else {
            part.start.col += step;
            part.end.col = part.start.col;
        }
        (cell, part)
    });
    Some(parts.collect())
}

pub(crate) fn own_key(sheet: &Sheet, cell: CellRef, source: &str) -> usize {
    let area = split(sheet, source).map(|(prefix, area)| format!("{prefix}{}", area.a1()));
    key(&format!("{}:{}", cell.a1(), area.unwrap_or_default()))
}

fn place(sheet: &mut Sheet, params: &Json, shape: Shape) -> Result<(), String> {
    let area = |key: &str| split(sheet, params[key].as_str()?);
    let (prefix, data) = area("range").ok_or(NO_AREA)?;
    let (other, spot) = area("location").ok_or(NO_AREA)?;
    if !other.is_empty() {
        return Err(NO_AREA.into());
    }
    let pairs = pairs(data, spot).ok_or(NO_MATCH)?;
    sheet.sparklines.retain(|line| !spot.contains(line.cell));
    let source = |part: &RangeRef| format!("{prefix}{}", part.a1());
    let first = pairs.first().filter(|_| pairs.len() > 1);
    let new = first.map(|(cell, part)| own_key(sheet, *cell, &source(part)));
    let new = new.map(|key| grouped(None, free(sheet, key), 0));
    let lines: Vec<Sparkline> = pairs
        .iter()
        .map(|(cell, part)| Sparkline {
            cell: *cell,
            source: source(part),
            kind: shape.kind,
            color: shape.color,
            markers: shape.markers,
            group: shape.group.or(new),
        })
        .collect();
    sheet.sparklines.extend(lines);
    Ok(())
}

fn is_with(line: &Sparkline, other: &Sparkline) -> bool {
    let id = |line: &Sparkline| line.group.map(|group| group.id);
    line.cell == other.cell || id(line).is_some() && id(line) == id(other)
}

fn together(sheet: &Sheet, areas: &[RangeRef]) -> Vec<CellRef> {
    let is_chosen = |line: &&Sparkline| areas.iter().any(|area| area.contains(line.cell));
    let chosen: Vec<&Sparkline> = sheet.sparklines.iter().filter(is_chosen).collect();
    let all = sheet.sparklines.iter();
    let all = all.filter(|line| chosen.iter().any(|one| is_with(line, one)));
    all.map(|line| line.cell).collect()
}

fn whole(areas: impl Iterator<Item = RangeRef>) -> Option<RangeRef> {
    areas.reduce(|all, area| all.union(&area))
}

pub fn told(sheet: &Sheet, active: CellRef, theme: &Theme) -> Option<Json> {
    let one = sheet.sparklines.iter().find(|line| line.cell == active)?;
    let members = || sheet.sparklines.iter().filter(|line| is_with(line, one));
    let (prefix, _) = split(sheet, &one.source).unwrap_or(("", RangeRef::cell(active)));
    let data = members().filter_map(|line| split(sheet, &line.source));
    let data = whole(data.map(|(_, area)| area));
    let place = whole(members().map(|line| RangeRef::cell(line.cell)));
    let mut told = json!({
        "type": named(one.kind),
        "color": one.color.hex(theme),
        "markers": one.markers,
        "range": data.map(|area| format!("{prefix}{}", area.a1())),
        "location": place.map(|area| area.a1()),
        "together": members().count(),
    });
    for (at, point) in POINTS.iter().enumerate() {
        told[*point] = is_on(one, at).into();
    }
    Some(told)
}

fn changed(
    sheet: &mut Sheet,
    id: &str,
    params: &Json,
    chosen: &[RangeRef],
    active: CellRef,
) -> Result<(), String> {
    let is_moved = id == CHANGE && params["range"].is_string();
    let spot = [RangeRef::cell(active)];
    let cells = together(sheet, if is_moved { &spot } else { chosen });
    if id == INSERT {
        return place(sheet, params, Shape::NEW.told(params));
    }
    if is_moved {
        let here = sheet.sparklines.iter().find(|line| line.cell == active);
        let shape = here.map_or(Shape::NEW, Shape::of).told(params);
        sheet.sparklines.retain(|line| !cells.contains(&line.cell));
        return place(sheet, params, shape);
    }
    if id == CLEAR {
        let is_group = params["group"] == true;
        sheet.sparklines.retain(|line| {
            let is_chosen = chosen.iter().any(|area| area.contains(line.cell));
            !(is_chosen || is_group && cells.contains(&line.cell))
        });
        return Ok(());
    }
    reshape(sheet, params, &cells);
    Ok(())
}

fn reshape(sheet: &mut Sheet, params: &Json, cells: &[CellRef]) {
    for at in 0..sheet.sparklines.len() {
        let line = sheet.sparklines.get(at);
        let Some(line) = line.filter(|line| cells.contains(&line.cell)) else {
            continue;
        };
        let own = free(sheet, own_key(sheet, line.cell, &line.source));
        let shape = Shape::of(line).told(params).pointed(params, own);
        if let Some(line) = sheet.sparklines.get_mut(at) {
            line.kind = shape.kind;
            line.color = shape.color;
            line.markers = shape.markers;
            line.group = shape.group;
        }
    }
}

impl Editor {
    pub(crate) fn sparklines(&mut self, id: &str, params: &Json) -> Result<Json, String> {
        let group = self.begin(id)?;
        let done = self.drawn_into(id, params);
        self.end(group, done.map(|()| Json::Null))
    }

    fn drawn_into(&mut self, id: &str, params: &Json) -> Result<(), String> {
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        let (at, active) = (document.sheet_index(), document.selection.active);
        let chosen = document.selection.ranges.clone();
        let book = Arc::make_mut(&mut document.wb);
        let sheet = book.sheet_mut(at).ok_or(NO_AREA)?;
        if sheet.is_protected() {
            return Err(PROTECTED.into());
        }
        changed(sheet, id, params, &chosen, active)
    }
}
