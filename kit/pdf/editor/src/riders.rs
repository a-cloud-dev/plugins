use crate::desk::Desk;
use crate::rules::{START, State, placed, stepped};
use pdfcraft_content::Op;
use pdfcraft_engine::{Edit, FieldProps, PageImage};
use std::ops::Range;

pub(crate) struct Drawing {
    pub levels: [f64; 2],
    turned: [f64; 6],
    pub bytes: Range<usize>,
}

impl Drawing {
    pub(crate) fn sunk(&self, by: f64) -> Option<String> {
        let [a, b, c, d, ..] = self.turned;
        let whole = a * d - b * c;
        let [x, y] = [c * by / whole, -a * by / whole];
        (whole.abs() > f64::EPSILON).then(|| format!("\nq 1 0 0 1 {x:.6} {y:.6} cm\n"))
    }
}

fn square(turned: [f64; 6]) -> [f64; 2] {
    let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let levels = corners.map(|corner| placed(turned, corner)[1]);
    levels
        .into_iter()
        .fold([f64::MAX, f64::MIN], |held, level| {
            [held[0].min(level), held[1].max(level)]
        })
}

pub(crate) fn drawings(ops: &[Op], images: &[PageImage]) -> Option<Vec<Drawing>> {
    let mut state = State {
        turned: START,
        wide: 1.0,
    };
    let (mut held, mut out, mut images) = (Vec::new(), Vec::new(), images.iter());
    for op in ops {
        let levels = if op.is("BI") {
            square(state.turned)
        } else if op.is("Do") {
            let image = images.next()?;
            if op.name(0) != Some(image.name.as_bytes()) {
                return None;
            }
            [image.rect[1], image.rect[3]]
        } else {
            stepped(op, &mut state, &mut held);
            continue;
        };
        out.push(Drawing {
            levels,
            turned: state.turned,
            bytes: op.span.start..op.span.end,
        });
    }
    images.next().is_none().then_some(out)
}

pub(crate) struct Rider {
    pub levels: [f64; 2],
    pub rect: [f64; 4],
    pub locked: bool,
    kind: Kind,
}

enum Kind {
    Link(usize, [f64; 4]),
    Note(usize),
    Field(String, usize, [f64; 4]),
}

fn shifted([left, low, right, high]: [f64; 4], [dx, dy]: [f64; 2]) -> [f64; 4] {
    [left + dx, low + dy, right + dx, high + dy]
}

impl Rider {
    pub(crate) fn sunk(&self, page: usize, by: f64) -> Edit {
        self.shifted(page, [0.0, -by])
    }

    pub(crate) fn note(&self) -> Option<usize> {
        match self.kind {
            Kind::Note(index) => Some(index),
            _ => None,
        }
    }

    pub(crate) fn shifted(&self, page: usize, by: [f64; 2]) -> Edit {
        match &self.kind {
            Kind::Link(index, rect) => Edit::SetLink {
                page,
                index: *index,
                rect: Some(shifted(*rect, by)),
                action: None,
                style: None,
            },
            Kind::Note(index) => Edit::MoveAnnotation {
                page,
                index: *index,
                dx: by[0],
                dy: by[1],
            },
            Kind::Field(name, place, rect) => Edit::SetFieldProps {
                name: name.clone(),
                props: Box::new(FieldProps {
                    rect: Some((*place, shifted(*rect, by))),
                    ..FieldProps::default()
                }),
            },
        }
    }
}

impl Desk {
    pub(crate) fn solid(&self, page: usize) -> Result<Vec<[f64; 4]>, String> {
        let document = self.document()?;
        let images = document.page_images(page);
        let widgets = document.form.iter().flat_map(|field| &field.widgets);
        let widgets = widgets.filter(|held| held.page == Some(page) && !held.hidden);
        let images = images.iter().map(|held| held.rect);
        Ok(images.chain(widgets.map(|held| held.rect)).collect())
    }

    pub(crate) fn riders(&self, page: usize) -> Result<Vec<Rider>, String> {
        let document = self.document()?;
        let ride = |rect: [f64; 4], locked, kind| Rider {
            levels: [rect[1], rect[3]],
            rect,
            locked,
            kind,
        };
        let links = document.links().iter().filter(|link| link.page == page);
        let links = links.map(|link| ride(link.rect, false, Kind::Link(link.index, link.rect)));
        let notes = document.info.annotations.iter();
        let notes = notes.filter(|note| note.page == page);
        let notes = notes.map(|note| {
            let rect = note.rect.map(f64::from);
            ride(rect, note.locked, Kind::Note(note.index))
        });
        let mut out: Vec<Rider> = links.chain(notes).collect();
        for field in document.form.iter() {
            for (place, widget) in field.widgets.iter().enumerate() {
                if widget.page == Some(page) {
                    let kind = Kind::Field(field.name.clone(), place, widget.rect);
                    out.push(ride(widget.rect, widget.locked, kind));
                }
            }
        }
        Ok(out)
    }
}
