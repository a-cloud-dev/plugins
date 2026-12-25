use crate::desk::Desk;
use crate::measures::point;
use pdf_pages::Changes;
use pdfcraft_engine::Edit;
use pdfcraft_render::PageInfo;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct LeaningPage {
    page: usize,
    lean: f64,
}

struct Turn {
    sine: f64,
    cosine: f64,
    right: f64,
    up: f64,
}

impl Turn {
    fn about_the_middle(sheet: &PageInfo, lean: f64) -> Self {
        let middle = [f64::from(sheet.width) / 2.0, f64::from(sheet.height) / 2.0];
        let [x, y] = point(sheet, middle);
        let (sine, cosine) = lean.to_radians().sin_cos();
        Self {
            sine,
            cosine,
            right: x - x * cosine + y * sine,
            up: y - x * sine - y * cosine,
        }
    }

    fn written(&self) -> String {
        let Self {
            sine,
            cosine,
            right,
            up,
        } = self;
        format!(
            "q {cosine:.6} {sine:.6} {:.6} {cosine:.6} {right:.4} {up:.4} cm\n",
            -sine
        )
    }

    fn of(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [
            x * self.cosine - y * self.sine + self.right,
            x * self.sine + y * self.cosine + self.up,
        ]
    }

    fn shift(&self, [left, low, right, high]: [f64; 4]) -> [f64; 2] {
        let middle = [f64::midpoint(left, right), f64::midpoint(low, high)];
        let [x, y] = self.of(middle);
        [x - middle[0], y - middle[1]]
    }

    fn quad(&self, held: [f32; 8]) -> [f64; 8] {
        let [a, b, c, d, e, f, g, h] = held.map(f64::from);
        let [[a, b], [c, d], [e, f], [g, h]] =
            [[a, b], [c, d], [e, f], [g, h]].map(|at| self.of(at));
        [a, b, c, d, e, f, g, h]
    }
}

impl Desk {
    pub(crate) fn straightened(&self, pages: &[LeaningPage]) -> Result<Edit, String> {
        let mut edits = Vec::new();
        for held in pages {
            let turn = Turn::about_the_middle(self.sheet(held.page)?, held.lean);
            let edit = self.redrawing(held.page, |ops| match ops {
                [first, .., last] => vec![
                    (first.span.start..first.span.start, turn.written()),
                    (last.span.end..last.span.end, "\nQ\n".into()),
                ],
                _ => Changes::new(),
            })?;
            if let Some(edit) = edit {
                edits.push(edit);
                edits.extend(self.turned_along(held.page, &turn)?);
            }
        }
        if edits.is_empty() {
            return Err("no page can be straightened".into());
        }
        Ok(Edit::Batch {
            label: "scan".into(),
            edits,
        })
    }

    fn turned_along(&self, page: usize, turn: &Turn) -> Result<Vec<Edit>, String> {
        let notes = self.document()?.info.annotations.iter();
        let shaped: Vec<(usize, Edit)> = notes
            .filter(|note| note.page == page && !note.locked)
            .filter_map(|note| {
                let index = note.index;
                let edit = if !note.quads.is_empty() {
                    let quads = note.quads.iter().map(|held| turn.quad(*held)).collect();
                    Edit::SetMarkupRange { page, index, quads }
                } else if !note.points.is_empty() {
                    let points = note.points.iter();
                    let points = points.map(|at| turn.of(at.map(f64::from))).collect();
                    Edit::ReshapeAnnotation {
                        page,
                        index,
                        points,
                    }
                } else {
                    return None;
                };
                Some((index, edit))
            })
            .collect();
        let is_shaped = |index: Option<usize>| shaped.iter().any(|(held, _)| Some(*held) == index);
        let riders = self.riders(page)?;
        let moved: Vec<Edit> = riders
            .iter()
            .filter(|held| !held.locked && !is_shaped(held.note()))
            .map(|held| held.shifted(page, turn.shift(held.rect)))
            .collect();
        Ok(shaped
            .into_iter()
            .map(|(_, edit)| edit)
            .chain(moved)
            .collect())
    }
}
