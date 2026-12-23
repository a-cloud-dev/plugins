use gridcraft_engine::model::LineIndex;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Breaks(Vec<(u32, f64)>);

impl Breaks {
    pub fn new(index: &LineIndex, firsts: &[u32], body: f64, step: f64) -> Self {
        let place = |at: usize| body + step * f64::from(u32::try_from(at).unwrap_or(u32::MAX));
        let shifts = firsts
            .iter()
            .enumerate()
            .map(|(at, line)| (*line, place(at) - index.start(*line)));
        Self(shifts.collect())
    }
}

pub(crate) struct Axis {
    index: LineIndex,
    breaks: Breaks,
}

impl Axis {
    pub fn new(index: LineIndex, breaks: Breaks) -> Self {
        Self { index, breaks }
    }

    pub fn start(&self, line: u32) -> f64 {
        let Breaks(breaks) = &self.breaks;
        let after = breaks.partition_point(|(first, _)| *first <= line);
        let shift = after.checked_sub(1).and_then(|at| breaks.get(at));
        self.index.start(line) + shift.map_or(0.0, |(_, shift)| *shift)
    }

    pub fn size(&self, line: u32) -> f64 {
        self.index.start(line + 1) - self.index.start(line)
    }

    pub fn length(&self, first: u32, last: u32) -> f64 {
        self.start(last) + self.size(last) - self.start(first)
    }

    pub fn at(&self, place: f64) -> u32 {
        let Breaks(breaks) = &self.breaks;
        let after =
            breaks.partition_point(|(first, shift)| self.index.start(*first) + shift <= place);
        let shift = after.checked_sub(1).and_then(|at| breaks.get(at));
        let found = self
            .index
            .at(place - shift.map_or(0.0, |(_, shift)| *shift));
        match breaks.get(after) {
            Some((next, _)) if after > 0 => found.min(next.saturating_sub(1)),
            Some(_) => 0,
            None => found,
        }
    }

    pub fn visible(&self, first: u32, last: u32) -> impl Iterator<Item = u32> + '_ {
        self.index.visible(first, last)
    }
}
