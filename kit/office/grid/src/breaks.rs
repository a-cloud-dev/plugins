use gridcraft_engine::cmd::print::{PrintOptions, SheetLayout, layouts};
use gridcraft_engine::core::RangeRef;
use gridcraft_engine::model::{PrintSettings, SheetViewMode, Workbook};
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::print::on_paper;
use crate::window::indexes;

pub(crate) const BREAK: &str = "surface.break";

const SMALLEST: u16 = 10;
const OUTSIDE: u8 = 0;
const SET: u8 = 1;
const FLOWING: u8 = 2;

fn laid_out(wb: &Workbook, sheet: usize) -> Option<SheetLayout> {
    layouts(wb, &PrintOptions::default())
        .into_iter()
        .find(|layout| layout.sheet == sheet)
}

fn kind(layout: &SheetLayout, line: u32, first: u32, set: &[u32]) -> u8 {
    if line == first {
        OUTSIDE
    } else if layout.manual_breaks && set.contains(&line) {
        SET
    } else {
        FLOWING
    }
}

struct Pull {
    rows: bool,
    from: u32,
    to: u32,
}

impl Pull {
    fn of(params: &Json) -> Option<Self> {
        let line = |key: &str| {
            params[key]
                .as_u64()
                .and_then(|line| u32::try_from(line).ok())
        };
        Some(Self {
            rows: params["rows"].as_bool()?,
            from: line("from")?,
            to: line("to")?,
        })
    }

    fn ends(&self, area: RangeRef) -> (u32, u32) {
        if self.rows {
            (area.start.row, area.end.row + 1)
        } else {
            (area.start.col, area.end.col + 1)
        }
    }

    fn area(&self, mut area: RangeRef) -> RangeRef {
        let (first, end) = self.ends(area);
        let (start, last) = if self.rows {
            (&mut area.start.row, &mut area.end.row)
        } else {
            (&mut area.start.col, &mut area.end.col)
        };
        if self.from == first {
            *start = self.to.min(end - 1);
        } else {
            *last = self.to.max(first + 1) - 1;
        }
        area
    }

    fn bands<'a>(&self, layout: &'a SheetLayout) -> &'a [(u32, u32)] {
        if self.rows {
            &layout.row_bands
        } else {
            &layout.col_bands
        }
    }

    fn breaks<'a>(&self, settings: &'a mut PrintSettings) -> &'a mut Vec<u32> {
        if self.rows {
            &mut settings.row_breaks
        } else {
            &mut settings.col_breaks
        }
    }

    fn one_page(&self, layout: &SheetLayout, first: u32) -> bool {
        self.bands(layout)
            .iter()
            .any(|(start, last)| *start <= first && *last + 1 >= self.to)
    }
}

fn largest(wb: &mut Workbook, sheet: usize, pull: &Pull, first: u32, now: u16) -> u16 {
    let mut fits = |scale: u16| {
        if let Some(sheet) = wb.sheet_mut(sheet) {
            sheet.print.scale = scale;
        }
        laid_out(wb, sheet).is_some_and(|layout| pull.one_page(&layout, first))
    };
    if fits(now) {
        return now;
    }
    let (mut least, mut most) = (SMALLEST, now);
    while most - least > 1 {
        let middle = least.midpoint(most);
        if fits(middle) {
            least = middle;
        } else {
            most = middle;
        }
    }
    least
}

fn setup(mut wb: Workbook, at: usize, pull: Pull) -> Option<Json> {
    let layout = laid_out(&wb, at)?;
    let (first, end) = pull.ends(layout.area);
    if pull.from == pull.to {
        return None;
    }
    if pull.from == first || pull.from == end {
        return Some(json!({ "printArea": pull.area(layout.area).a1() }));
    }
    let band = pull
        .bands(&layout)
        .iter()
        .find(|(_, last)| *last + 1 == pull.from)?;
    let settings = &mut wb.sheet_mut(at)?.print;
    if !layout.manual_breaks {
        settings.row_breaks.clear();
        settings.col_breaks.clear();
        settings.fit_to = None;
    }
    let was = (layout.scale * 100.0).round() as u16;
    let set = pull.breaks(settings).contains(&pull.from);
    let within = pull.from.min(pull.to)..=pull.from.max(pull.to);
    let to = pull.to.min(end);
    pull.breaks(settings).retain(|line| !within.contains(line));
    if (first + 1..end).contains(&to) {
        pull.breaks(settings).push(to);
        pull.breaks(settings).sort_unstable();
    }
    let grown = to > pull.from && !(set && to == end);
    let (rows, cols) = (settings.row_breaks.clone(), settings.col_breaks.clone());
    let pull = Pull { to, ..pull };
    let scale = if grown {
        largest(&mut wb, at, &pull, band.0, was)
    } else {
        was
    };
    let counted = |lines: Vec<u32>| lines.into_iter().map(|line| line + 1).collect::<Vec<_>>();
    let mut wanted = json!({ "rowBreaks": counted(rows), "colBreaks": counted(cols) });
    if scale != was || !layout.manual_breaks {
        wanted["scale"] = json!(scale);
    }
    Some(wanted)
}

impl Editor {
    pub(crate) fn pull_break(&mut self, params: &Json) -> Result<Json, String> {
        let pull = Pull::of(params).ok_or("a break needs rows, from and to")?;
        let document = self.document()?;
        let wb = on_paper(&document.wb, self.language).into_owned();
        match setup(wb, document.sheet_index(), pull) {
            Some(wanted) => self.apply("pageLayout.pageSetup", wanted),
            None => Ok(json!({ "value": null, "requests": [] })),
        }
    }

    pub(crate) fn breaks(&self) -> Json {
        let Some(sheet) = self
            .sheet()
            .filter(|sheet| sheet.view == SheetViewMode::PageBreakPreview)
        else {
            return json!([]);
        };
        let Ok(document) = self.document() else {
            return json!([]);
        };
        let wb = on_paper(&document.wb, self.language);
        let (rows, cols) = indexes(sheet);
        let Some(layout) = laid_out(&wb, document.sheet_index()) else {
            return json!([]);
        };
        let (area, set) = (layout.area, &layout.settings);
        layout
            .pages
            .iter()
            .filter_map(|(row, col)| {
                let (top, bottom) = *layout.row_bands.get(*row)?;
                let (left, right) = *layout.col_bands.get(*col)?;
                let (x, y) = (cols.start(left), rows.start(top));
                Some(json!([
                    x,
                    y,
                    cols.start(right + 1) - x,
                    rows.start(bottom + 1) - y,
                    kind(&layout, top, area.start.row, &set.row_breaks),
                    kind(&layout, left, area.start.col, &set.col_breaks),
                ]))
            })
            .collect()
    }
}
