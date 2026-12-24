use pdfcraft_content::Op;
use std::ops::Range;

pub(crate) const PAINTS: [&str; 11] = ["f", "F", "f*", "S", "s", "B", "B*", "b", "b*", "n", "Do"];
pub(crate) const PATHS: [&str; 7] = ["m", "l", "c", "v", "y", "h", "re"];
pub(crate) const CLIPS: [&str; 2] = ["W", "W*"];
pub(crate) const START: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub(crate) struct Rule {
    pub from: f64,
    pub to: f64,
    pub level: f64,
    pub thick: f64,
    pub low: f64,
    pub high: f64,
    pub bytes: Range<usize>,
}

#[derive(Clone, Copy)]
pub(crate) struct State {
    pub turned: [f64; 6],
    pub wide: f64,
}

pub(crate) fn numbers<const MANY: usize>(op: &Op) -> Option<[f64; MANY]> {
    let mut out = [0.0; MANY];
    for (at, slot) in out.iter_mut().enumerate() {
        *slot = op.num(at)?;
    }
    Some(out)
}

pub(crate) fn within(inner: [f64; 6], outer: [f64; 6]) -> [f64; 6] {
    let [a, b, c, d, e, f] = inner;
    let [x, y] = placed(outer, [e, f]);
    [
        a * outer[0] + b * outer[2],
        a * outer[1] + b * outer[3],
        c * outer[0] + d * outer[2],
        c * outer[1] + d * outer[3],
        x,
        y,
    ]
}

pub(crate) fn placed(by: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] {
    [by[0] * x + by[2] * y + by[4], by[1] * x + by[3] * y + by[5]]
}

fn drawn(path: &[&Op], paint: &Op, state: State) -> Option<Rule> {
    let first = path.first()?;
    let (corners, wide) = match path {
        [only] if only.is("re") && ["f", "F", "f*"].iter().any(|name| paint.is(name)) => {
            let [x, y, w, h] = numbers::<4>(only)?;
            ([[x, y], [x + w, y + h]], 0.0)
        }
        [from, to] if from.is("m") && to.is("l") && paint.is("S") => {
            ([numbers::<2>(from)?, numbers::<2>(to)?], state.wide)
        }
        _ => return None,
    };
    let [a, b] = corners.map(|corner| placed(state.turned, corner));
    let across = state.turned[2].hypot(state.turned[3]);
    Some(Rule {
        from: a[0].min(b[0]),
        to: a[0].max(b[0]),
        level: f64::midpoint(a[1], b[1]),
        thick: (a[1] - b[1]).abs() + wide * across,
        low: a[1].min(b[1]),
        high: a[1].max(b[1]),
        bytes: first.span.start..paint.span.end,
    })
}

pub(crate) fn stepped(op: &Op, state: &mut State, held: &mut Vec<State>) {
    if op.is("q") {
        held.push(*state);
    } else if op.is("Q") {
        *state = held.pop().unwrap_or(*state);
    } else if op.is("cm") {
        if let Some(by) = numbers::<6>(op) {
            state.turned = within(by, state.turned);
        }
    } else if op.is("w") {
        state.wide = op.num(0).unwrap_or(state.wide);
    }
}

pub(crate) fn rules(ops: &[Op]) -> Vec<Rule> {
    let mut state = State {
        turned: START,
        wide: 1.0,
    };
    let (mut held, mut path, mut out) = (Vec::new(), Vec::new(), Vec::new());
    let mut clips = false;
    for op in ops {
        if PATHS.iter().any(|name| op.is(name)) {
            path.push(op);
        } else if CLIPS.iter().any(|name| op.is(name)) {
            clips = true;
        } else if PAINTS.iter().any(|name| op.is(name)) {
            if !clips {
                out.extend(drawn(&path, op, state));
            }
            path.clear();
            clips = false;
        } else {
            stepped(op, &mut state, &mut held);
        }
    }
    out
}
