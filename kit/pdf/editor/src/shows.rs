use crate::rules::{START, numbers, placed, within};
use pdfcraft_content::Op;
use std::ops::Range;

pub(crate) struct Shown {
    pub place: Option<[f64; 2]>,
    pub rise: f64,
    pub up: f64,
    pub bytes: Range<usize>,
}

#[derive(Clone, Copy)]
struct State {
    turned: [f64; 6],
    rise: f64,
    leading: f64,
}

struct Pen {
    state: State,
    held: Vec<State>,
    row: [f64; 6],
    moved: bool,
}

impl Pen {
    fn step(&mut self, x: f64, y: f64) {
        self.row = within([1.0, 0.0, 0.0, 1.0, x, y], self.row);
        self.moved = true;
    }

    fn set(&mut self, row: [f64; 6]) {
        self.row = row;
        self.moved = true;
    }

    fn graphics(&mut self, op: &Op) {
        if op.is("q") {
            self.held.push(self.state);
        } else if op.is("Q") {
            self.state = self.held.pop().unwrap_or(self.state);
        } else if op.is("Ts") {
            self.state.rise = op.num(0).unwrap_or(self.state.rise);
        } else if op.is("TL") {
            self.state.leading = op.num(0).unwrap_or(self.state.leading);
        } else if let Some(by) = numbers::<6>(op).filter(|_| op.is("cm")) {
            self.state.turned = within(by, self.state.turned);
        }
    }

    fn places(&mut self, op: &Op) {
        if op.is("BT") {
            self.set(START);
        } else if op.is("T*") || op.is("'") || op.is("\"") {
            self.step(0.0, -self.state.leading);
        } else if let Some(row) = numbers::<6>(op).filter(|_| op.is("Tm")) {
            self.set(row);
        } else if let Some([x, y]) = numbers::<2>(op).filter(|_| op.is("Td") || op.is("TD")) {
            if op.is("TD") {
                self.state.leading = -y;
            }
            self.step(x, y);
        }
    }
}

pub(crate) fn shows(ops: &[Op]) -> Vec<Shown> {
    let mut pen = Pen {
        state: State {
            turned: START,
            rise: 0.0,
            leading: 0.0,
        },
        held: Vec::new(),
        row: START,
        moved: true,
    };
    let mut out = Vec::new();
    for op in ops {
        pen.graphics(op);
        pen.places(op);
        if ["Tj", "TJ", "'", "\""].iter().any(|name| op.is(name)) {
            let turned = within(pen.row, pen.state.turned);
            let place = placed(turned, [0.0, pen.state.rise]);
            out.push(Shown {
                place: pen.moved.then_some(place),
                rise: pen.state.rise,
                up: turned[3],
                bytes: op.span.start..op.span.end,
            });
            pen.moved = false;
        }
    }
    out
}
