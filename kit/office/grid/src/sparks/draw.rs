use gridcraft_chart::{Prim, render_sparkline_vector};
use gridcraft_engine::calc;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{Sparkline, SparklineKind, Theme};
use serde_json::Value as Json;

use super::looks::{Looks, POINTS, is_on};
use crate::window::Painter;

const MOST_POINTS: usize = 10_000;
const SPARK: [u8; 3] = [0x15, 0x60, 0x82];
const MARKERS: &str = "markers";

struct Values {
    all: Vec<f64>,
    least: f64,
    most: f64,
}

impl Values {
    fn of(values: &[Option<f64>], kind: SparklineKind) -> Self {
        let is_drawn =
            |value: &f64| value.is_finite() && !(kind == SparklineKind::WinLoss && *value == 0.0);
        let all: Vec<f64> = values.iter().flatten().copied().filter(is_drawn).collect();
        Self {
            least: all.iter().copied().fold(f64::INFINITY, f64::min),
            most: all.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            all,
        }
    }

    fn is_point(&self, at: usize, point: &str) -> bool {
        let value = self.all.get(at).copied().unwrap_or_default();
        match point {
            "high" => value >= self.most,
            "low" => value <= self.least,
            "first" => at == 0,
            "last" => at + 1 == self.all.len(),
            _ => value < 0.0,
        }
    }
}

fn pointed(
    drawn: Vec<Prim>,
    line: &Sparkline,
    values: &Values,
    colored: impl Fn(&str) -> [u8; 3],
) -> Vec<Prim> {
    let mut next = 0;
    let own = |at: usize| {
        let mut on = POINTS
            .iter()
            .enumerate()
            .filter(|(bit, _)| is_on(line, *bit));
        on.find(|(_, name)| values.is_point(at, name))
            .map(|(_, name)| colored(name))
    };
    let opaque = |[r, g, b]: [u8; 3]| [r, g, b, u8::MAX];
    let series = drawn.iter().find_map(|part| match part {
        Prim::Line { color, .. } => Some(*color),
        _ => None,
    });
    let part = |mut part: Prim| {
        let (Prim::Circle { fill, .. } | Prim::Rect { fill, .. }) = &mut part else {
            return Some(part);
        };
        let own = own(next).map(opaque);
        next += 1;
        let is_line = line.kind == SparklineKind::Line;
        let markers = (is_line && line.markers).then(|| opaque(colored(MARKERS)));
        let lonely = series.is_none().then_some(*fill).flatten();
        *fill = Some(own.or(markers).or(lonely)?);
        Some(part)
    };
    drawn.into_iter().filter_map(part).collect()
}

fn bars(drawn: &mut [Prim], [r, g, b]: [u8; 3]) {
    for part in drawn {
        if let Prim::Rect { fill, .. } = part {
            *fill = Some([r, g, b, u8::MAX]);
        }
    }
}

fn is_marked(line: &Sparkline) -> bool {
    line.markers || (0..POINTS.len()).any(|point| is_on(line, point))
}

pub(crate) fn sparkline(painter: &Painter<'_>, cell: CellRef, width: f32) -> Option<Json> {
    let lines = &painter.sheet.sparklines;
    let line = lines.iter().find(|line| line.cell == cell)?;
    let values: Vec<Option<f64>> =
        match calc::evaluate(painter.wb, painter.at, line.cell, &line.source) {
            Value::Array(values) => values.iter().take(MOST_POINTS).map(Value::as_f64).collect(),
            value => vec![value.as_f64()],
        };
    let theme: &Theme = &painter.wb.theme;
    let color = line.color.resolve(theme).unwrap_or(SPARK);
    let height = painter.sheet.row_height(cell.row);
    let [r, g, b] = color;
    let shown = [r, g, b, u8::MAX];
    let mut drawn =
        render_sparkline_vector(line.kind, &values, shown, is_marked(line), width, height);
    bars(&mut drawn, color);
    let held = Values::of(&values, line.kind);
    let looks: &Looks = painter.looks;
    let colored = |point: &str| looks.color(line, point, theme);
    serde_json::to_value(pointed(drawn, line, &held, colored)).ok()
}
