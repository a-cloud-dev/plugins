use crate::rules::{CLIPS, PAINTS, PATHS, START, State, placed, stepped};
use pdfcraft_content::Op;
use std::ops::Range;

const EVEN: f64 = 1e-6;

pub(crate) struct Figure {
    parts: Vec<(Vec<[f64; 2]>, &'static str)>,
    turned: [f64; 6],
    pub clips: bool,
    pub bytes: Range<usize>,
}

fn part(op: &Op) -> Vec<(Vec<[f64; 2]>, &'static str)> {
    let at = |index: usize| op.num(index).unwrap_or_default();
    let points = |count: usize| (0..count).map(|to| [at(2 * to), at(2 * to + 1)]).collect();
    if op.is("re") {
        let [x, y, w, h] = [at(0), at(1), at(2), at(3)];
        let corners = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        return vec![(corners, "re")];
    }
    let known = [("m", 1), ("l", 1), ("c", 3), ("v", 2), ("y", 2), ("h", 0)];
    let known = known.into_iter().find(|(name, _)| op.is(name));
    known.map_or_else(Vec::new, |(name, count)| vec![(points(count), name)])
}

fn written(points: &[[f64; 2]], name: &str) -> String {
    if let ("re", [a, b, c, d]) = (name, points) {
        let is_even = (a[1] - b[1]).abs() + (a[0] - d[0]).abs() < EVEN;
        return if is_even {
            let (wide, tall) = (c[0] - a[0], c[1] - a[1]);
            format!("{:.4} {:.4} {wide:.4} {tall:.4} re\n", a[0], a[1])
        } else {
            let line = |point: &[f64; 2]| written(&[*point], "l");
            written(&[*a], "m") + &line(b) + &line(c) + &line(d) + "h\n"
        };
    }
    let points = points.iter().map(|[x, y]| format!("{x:.4} {y:.4} "));
    points.collect::<String>() + name + "\n"
}

impl Figure {
    pub(crate) fn levels(&self) -> [f64; 2] {
        let points = self.parts.iter().flat_map(|(points, _)| points);
        let levels = points.map(|point| placed(self.turned, *point)[1]);
        levels.fold([f64::MAX, f64::MIN], |[low, high], level| {
            [low.min(level), high.max(level)]
        })
    }

    pub(crate) fn sunk(&self, by: f64, takes: impl Fn(f64) -> bool) -> Option<String> {
        let [a, b, c, d, ..] = self.turned;
        let whole = a * d - b * c;
        if whole.abs() < f64::EPSILON {
            return None;
        }
        let mut out = String::from("\n");
        for (points, name) in &self.parts {
            let moved = points.iter().map(|point| {
                let is_taken = takes(placed(self.turned, *point)[1]);
                let by = if is_taken { by / whole } else { 0.0 };
                [point[0] + c * by, point[1] - a * by]
            });
            out.push_str(&written(&moved.collect::<Vec<_>>(), name));
        }
        Some(out)
    }
}

pub(crate) fn figures(ops: &[Op]) -> Vec<Figure> {
    let mut state = State {
        turned: START,
        wide: 1.0,
    };
    let (mut held, mut path, mut out) = (Vec::new(), Vec::<&Op>::new(), Vec::new());
    let mut clips = false;
    for op in ops {
        if PATHS.iter().any(|name| op.is(name)) {
            path.push(op);
        } else if CLIPS.iter().any(|name| op.is(name)) {
            clips = true;
        } else if PAINTS.iter().any(|name| op.is(name)) {
            if let Some((first, last)) = path.first().zip(path.last()) {
                out.push(Figure {
                    parts: path.iter().flat_map(|op| part(op)).collect(),
                    turned: state.turned,
                    clips,
                    bytes: first.span.start..last.span.end,
                });
            }
            path.clear();
            clips = false;
        } else {
            stepped(op, &mut state, &mut held);
        }
    }
    out
}
