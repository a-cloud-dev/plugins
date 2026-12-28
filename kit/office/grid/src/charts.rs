use std::sync::Arc;

use gridcraft_engine::io::open_bytes;
use gridcraft_engine::model::{Anchor, Chart, Sheet, Workbook};

use crate::cropped::Cropped;
use crate::described;
use crate::filters;
use crate::sources::found;
use crate::sparks::Looks;

pub fn opened(name: &str, bytes: &[u8]) -> Result<(Workbook, Vec<String>, Looks), String> {
    let shown = Cropped::of(bytes);
    let bytes = shown.as_ref().map_or(bytes, |(_, shown)| shown);
    let (mut book, warnings) = open_bytes(name, bytes).map_err(|error| error.to_string())?;
    for sheet in &mut book.sheets {
        if !sheet.charts.is_empty() {
            Arc::make_mut(sheet).charts.iter_mut().for_each(found);
        }
        if sheet.preserved.is_some() && !sheet.charts.is_empty() {
            settle(Arc::make_mut(sheet));
        }
    }
    filters::opened(&mut book);
    described::taken(&mut book, bytes);
    let looks = Looks::of(&mut book, bytes);
    Ok((book, warnings, looks))
}

fn settle(sheet: &mut Sheet) {
    let Some(preserved) = &mut sheet.preserved else {
        return;
    };
    for kept in &mut Arc::make_mut(preserved).charts {
        if let Some(chart) = sheet.charts.iter().find(|chart| chart.id == kept.id) {
            kept.chart = Chart {
                id: 0,
                anchor: Anchor::default(),
                ..chart.clone()
            };
        }
    }
}
