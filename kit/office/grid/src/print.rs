use std::borrow::Cow;

use gridcraft_engine::cf::CfCache;
use gridcraft_engine::cmd::print::{
    HfContext, PrintOptions, SheetLayout, expand_header_footer, hf_date_time, layouts, render_pdf,
};
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{NumFmt, PrintSettings, SheetViewMode, Workbook};
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::language::Language;
use crate::window::{indexes, sheet_part};

const SHEET_OF_PAPER: &str = "A4";

pub(crate) fn on_paper(wb: &Workbook, language: Language) -> Cow<'_, Workbook> {
    let open = |settings: &PrintSettings| settings.paper.is_empty();
    if language == Language::English || !wb.sheets.iter().any(|sheet| open(&sheet.print)) {
        return Cow::Borrowed(wb);
    }
    let mut wb = wb.clone();
    for at in 0..wb.sheets.len() {
        if let Some(sheet) = wb.sheet_mut(at).filter(|sheet| open(&sheet.print)) {
            sheet.print.paper = SHEET_OF_PAPER.into();
        }
    }
    Cow::Owned(wb)
}

fn quoted(text: &str) -> String {
    let inside = text.replace('"', "\"\\\"\"");
    format!("\"{inside}\"")
}

fn in_words(mut wb: Workbook, language: Language) -> Workbook {
    for at in 0..wb.sheets.len() {
        let numbers: Vec<(CellRef, String)> = wb.sheet(at).map_or_else(Vec::new, |sheet| {
            sheet
                .cells
                .iter()
                .filter(|(_, cell)| matches!(cell.value, Value::Number(_) | Value::Bool(_)))
                .map(|(place, cell)| {
                    let style = wb.styles.get(sheet.style_id(place));
                    let shown = language.shown(&cell.value, style.num_fmt.as_str(), &wb);
                    (place, shown.text)
                })
                .collect()
        });
        for (place, text) in numbers {
            let Some(sheet) = wb.sheet(at) else { continue };
            let mut style = wb.styles.get(sheet.style_id(place)).clone();
            if style.num_fmt.as_str() == "checkbox" {
                continue;
            }
            style.num_fmt = NumFmt::new(&quoted(&text));
            let id = wb.styles.intern(style);
            if let Some(sheet) = wb.sheet_mut(at) {
                sheet.set_style(place, id);
            }
        }
    }
    wb
}

fn heading(settings: &PrintSettings, number: usize) -> (&str, &str) {
    if number == 1 && settings.different_first {
        (&settings.first_header, &settings.first_footer)
    } else if number.is_multiple_of(2) && settings.different_odd_even {
        (&settings.even_header, &settings.even_footer)
    } else {
        (&settings.header, &settings.footer)
    }
}

impl Editor {
    pub fn pages(&self, name: &str, all: bool) -> Json {
        let Ok(document) = self.document() else {
            return Json::Null;
        };
        let wb = on_paper(&document.wb, self.language);
        let options = PrintOptions {
            all_sheets: all,
            ..PrintOptions::default()
        };
        let found = layouts(&wb, &options);
        let count = found.iter().map(|layout| layout.pages.len()).sum();
        let mut pages = Vec::new();
        for layout in &found {
            for (row, col) in &layout.pages {
                let context = self.context(&wb, layout, name, (pages.len() + 1, count));
                pages.push(page(layout, (*row, *col), &context));
            }
        }
        Json::from(pages)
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
        let found = layouts(&wb, &PrintOptions::default());
        let frames: Vec<Json> = found
            .iter()
            .flat_map(|layout| layout.pages.iter().map(move |page| (layout, page)))
            .filter_map(|(layout, (row, col))| {
                let (top, bottom) = layout.row_bands.get(*row)?;
                let (left, right) = layout.col_bands.get(*col)?;
                let (x, y) = (cols.start(*left), rows.start(*top));
                Some(json!([
                    x,
                    y,
                    cols.start(right + 1) - x,
                    rows.start(bottom + 1) - y
                ]))
            })
            .collect();
        Json::from(frames)
    }

    pub(crate) fn context(
        &self,
        wb: &Workbook,
        layout: &SheetLayout,
        name: &str,
        (page, pages): (usize, usize),
    ) -> HfContext {
        let (date, time) = hf_date_time(wb);
        let german = self.language == Language::German;
        let turned = |date: &str| {
            let parts: Vec<&str> = date.split('/').collect();
            match parts.as_slice() {
                [month, day, year] => format!("{day:0>2}.{month:0>2}.{year}"),
                _ => date.to_string(),
            }
        };
        HfContext {
            page,
            pages,
            sheet: wb
                .sheet(layout.sheet)
                .map(|sheet| sheet.name.clone())
                .unwrap_or_default(),
            file: name.to_string(),
            path: String::new(),
            date: if german { turned(&date) } else { date },
            time,
        }
    }

    pub fn part(&self, at: usize, rows: [u32; 4], cols: [u32; 4]) -> Json {
        self.document().map_or(Json::Null, |document| {
            sheet_part(
                &document.wb,
                at,
                self.language,
                &mut CfCache::new(),
                (rows, cols),
            )
        })
    }

    pub(crate) fn printed(&self, name: &str) -> Result<Vec<u8>, String> {
        let document = self.document()?;
        let wb = on_paper(&document.wb, self.language).into_owned();
        let wb = match self.language {
            Language::English => wb,
            Language::German => in_words(wb, self.language),
        };
        let options = PrintOptions {
            all_sheets: true,
            ..PrintOptions::default()
        };
        render_pdf(&wb, &layouts(&wb, &options), name, "")
            .map(|pdf| pdf.bytes)
            .map_err(|error| error.to_string())
    }
}

pub(crate) fn texts(settings: &PrintSettings, context: &HfContext) -> (Vec<Json>, Vec<Json>) {
    let (header, footer) = heading(settings, context.page);
    let parts = |spec: &str| {
        expand_header_footer(spec, context)
            .iter()
            .map(|part| json!({ "text": part.text, "bold": part.bold, "italic": part.italic, "size": part.size }))
            .collect()
    };
    (parts(header), parts(footer))
}

fn page(layout: &SheetLayout, (row, col): (usize, usize), context: &HfContext) -> Json {
    let settings = &layout.settings;
    let (header, footer) = texts(settings, context);
    json!({
        "sheet": layout.sheet,
        "width": layout.page_w,
        "height": layout.page_h,
        "margins": layout.margins,
        "scale": layout.scale,
        "rows": lines(layout.title_rows, layout.row_bands.get(row)),
        "cols": lines(layout.title_cols, layout.col_bands.get(col)),
        "header": header,
        "footer": footer,
        "gridlines": settings.gridlines,
        "headings": settings.headings,
        "centre": [settings.center_h, settings.center_v],
    })
}

fn lines(titles: Option<(u32, u32)>, band: Option<&(u32, u32)>) -> [u32; 4] {
    let (first, last) = band.copied().unwrap_or((0, 0));
    match titles {
        Some((from, _)) if first > from => {
            let to = titles.map_or(from, |(_, to)| to).min(first - 1);
            [from, to + 1, first, last]
        }
        _ => [0, 0, first, last],
    }
}
