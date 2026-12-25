use crate::comments::Look;
use crate::desk::Desk;
use crate::measures::{Point, point};
use pdf_pages::page_of;
use pdfcraft_engine::Edit;
use pdfcraft_engine::measure::number_format::{Formats, NumberFormat, Remainder};
use pdfcraft_engine::measure::snap::{Geometry, SnapKind, SnapOptions};
use pdfcraft_engine::measure::{Kind, NewMeasurement, PageUnit, Scale};
use pdfcraft_render::PageInfo;
use serde::Deserialize;
use serde_json::{Value, json};

const MOST_PLACES: u8 = 4;
const DAMAGED: &str = "the measurement is not complete";

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Extent {
    Distance,
    Perimeter,
    Area,
}

impl From<Extent> for Kind {
    fn from(extent: Extent) -> Self {
        match extent {
            Extent::Distance => Self::Distance,
            Extent::Perimeter => Self::Perimeter,
            Extent::Area => Self::Area,
        }
    }
}

#[derive(Deserialize)]
pub struct Gauge {
    paper: f64,
    real: f64,
    unit: String,
    places: u8,
    comma: bool,
}

impl Gauge {
    fn format(&self, unit: &str, factor: f64) -> Vec<NumberFormat> {
        let (decimal, thousands) = if self.comma { (",", ".") } else { (".", ",") };
        vec![NumberFormat {
            unit: unit.into(),
            factor,
            remainder: Remainder::Decimal,
            denominator: 10_i64.pow(u32::from(self.places.min(MOST_PLACES))),
            exact: true,
            thousands: thousands.into(),
            decimal: decimal.into(),
            before: " ".into(),
            after: String::new(),
            prefix: false,
        }]
    }

    fn scale(&self, sheet: &PageInfo) -> Result<Scale, String> {
        let (from, to) = (point(sheet, [0.0, 0.0]), point(sheet, [1.0, 0.0]));
        let unit = self.unit.trim();
        let mut scale = Scale::ratio(
            from,
            to,
            self.paper,
            PageUnit::Mm,
            self.real,
            unit,
            self.places.min(MOST_PLACES),
        )
        .map_err(|error| error.to_string())?;
        scale.area_unit = format!("{unit}²");
        scale.formats = Some(Formats {
            x: self.format(unit, scale.x),
            y: None,
            cyx: 1.0,
            distance: self.format(unit, 1.0),
            area: self.format(&scale.area_unit, 1.0),
        });
        Ok(scale)
    }
}

pub(crate) fn measured(
    desk: &Desk,
    page: usize,
    extent: Extent,
    points: &[Point],
    gauge: &Gauge,
    look: &Look,
) -> Result<Edit, String> {
    let sheet = desk.sheet(page)?;
    Ok(Edit::AddMeasurement(NewMeasurement {
        page,
        kind: extent.into(),
        points: points.iter().map(|at| point(sheet, *at)).collect(),
        scale: gauge.scale(sheet)?,
        style: look.style(),
        label: String::new(),
        author: desk.person.clone(),
    }))
}

pub(crate) struct Lines {
    page: usize,
    stamp: u64,
    drawn: Geometry,
}

const fn named(kind: SnapKind) -> &'static str {
    match kind {
        SnapKind::Endpoint => "end",
        SnapKind::Midpoint => "middle",
        SnapKind::Intersection => "crossing",
        SnapKind::Path => "line",
    }
}

impl Desk {
    pub(crate) fn snapped(&mut self, asked: &Value) -> Result<Value, String> {
        let page = page_of(asked);
        let at: Point = serde_json::from_value(asked["at"].clone()).map_err(|_| DAMAGED)?;
        let reach = asked["reach"].as_f64().ok_or(DAMAGED)?;
        let stamp = self.stamp()?;
        let is_known = |lines: &Lines| lines.page == page && lines.stamp == stamp;
        if !self.lines.as_ref().is_some_and(is_known) {
            let drawn = self.document()?.measurement_paths(page)?;
            self.lines = Some(Lines { page, stamp, drawn });
        }
        let sheet = self.sheet(page)?;
        let found = match &self.lines {
            Some(lines) => lines
                .drawn
                .snap(point(sheet, at), reach, SnapOptions::default())
                .map_err(|error| error.to_string())?,
            None => None,
        };
        Ok(found.map_or(Value::Null, |found| {
            let at = sheet.user_to_view_f64(found.point[0], found.point[1]);
            json!({ "at": at, "kind": named(found.kind) })
        }))
    }
}
