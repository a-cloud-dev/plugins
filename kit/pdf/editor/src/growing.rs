use crate::carrier::Changes;
use crate::desk::Desk;
use crate::figures::{Figure, figures};
use crate::riders::{Drawing, Rider, drawings};
use crate::shows::shows;
use crate::spread::together;
use pdfcraft_content::Op;
use pdfcraft_engine::{Edit, PageImage, TextBlock};

const EVEN: f64 = 1.0;
const LEAD: f64 = 1.25;
const MARGIN: f64 = 20.0;
const MORE: usize = 2;
const MOST: usize = 12;

pub(crate) struct Push {
    pub page: usize,
    pub from: f64,
    pub by: f64,
    pub size: f64,
}

struct Sink {
    from: f64,
    to: f64,
    by: f64,
}

impl Sink {
    fn takes(&self, level: f64) -> bool {
        level < self.from + EVEN && level > self.to - EVEN
    }

    fn bears(&self, [low, high]: [f64; 2]) -> bool {
        self.takes(low.midpoint(high))
    }

    fn carries(&self, [low, high]: [f64; 2]) -> bool {
        self.takes(low) && high <= self.from + EVEN
    }
}

fn end_of(held: impl Iterator<Item = [f64; 2]>, push: &Push) -> Option<f64> {
    let (from, by) = (push.from, push.by.abs());
    let is_ground = |[low, high]: &[f64; 2]| *low < MARGIN && *high > from + EVEN;
    let is_below = |[low, _]: &[f64; 2]| *low < from + EVEN;
    let below = held.filter(|held| is_below(held) && !is_ground(held));
    let mut below: Vec<[f64; 2]> = below.collect();
    below.sort_by(|a, b| b[1].total_cmp(&a[1]));
    let mut end = from;
    for [low, high] in below {
        if end - high > by + push.size {
            return Some(end);
        }
        end = end.min(low);
    }
    (end - by > MARGIN).then_some(end)
}

fn found(
    ops: &[Op],
    images: &[PageImage],
    texts: &[[f64; 4]],
    riders: &[Rider],
    push: &Push,
) -> Option<(Changes, Sink)> {
    if ops.iter().any(|op| op.is("sh")) {
        return None;
    }
    let (forms, drawings) = (figures(ops), drawings(ops, images)?);
    let is_low = |[low, high]: &[f64; 2]| low.midpoint(*high) <= push.from;
    let riding = riders.iter().map(|held| held.levels).filter(is_low);
    let riding = riding.map(|[low, high]| [low, high.min(push.from)]);
    let drawn = drawings.iter().map(|held| held.levels);
    let lines = texts.iter().map(|rect| [rect[1], rect[3]]);
    let forms_there = forms.iter().filter(|form| !form.clips).map(Figure::levels);
    let to = end_of(lines.chain(forms_there).chain(drawn).chain(riding), push)?;
    let sink = Sink {
        from: push.from,
        to,
        by: push.by,
    };
    let is_stuck = |held: &Rider| held.locked && sink.bears(held.levels);
    let is_torn = |held: &Drawing| sink.takes(held.levels[0]) && !sink.carries(held.levels);
    if riders.iter().any(is_stuck) || drawings.iter().any(is_torn) {
        return None;
    }
    let mut changes = sunk(ops, &forms, &sink)?;
    for held in drawings.iter().filter(|held| sink.carries(held.levels)) {
        let (start, end) = (held.bytes.start, held.bytes.end);
        changes.push((start..start, held.sunk(push.by)?));
        changes.push((end..end, "\nQ\n".to_owned()));
    }
    Some((changes, sink))
}

fn sunk(ops: &[Op], forms: &[Figure], sink: &Sink) -> Option<Changes> {
    let mut out = Changes::new();
    for form in forms.iter().filter(|form| sink.takes(form.levels()[0])) {
        let path = form.sunk(sink.by, |level| sink.takes(level))?;
        out.push((form.bytes.clone(), path));
    }
    let mut own = false;
    for shown in shows(ops) {
        if let Some([_, y]) = shown.place {
            own = sink.takes(y);
        }
        if own {
            if shown.up.abs() < f64::EPSILON {
                return None;
            }
            let (rise, back) = (shown.rise - sink.by / shown.up, shown.rise);
            let (start, end) = (shown.bytes.start, shown.bytes.end);
            out.push((start..start, format!("\n{rise} Ts\n")));
            out.push((end..end, format!("\n{back} Ts\n")));
        }
    }
    Some(out)
}

impl Desk {
    pub(crate) fn sinking(&mut self, push: &Push) -> Result<Option<Edit>, String> {
        let Push { page, from, by, .. } = *push;
        let riders = self.riders(page)?;
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let lines = document.text_lines(page);
        let texts: Vec<[f64; 4]> = lines.iter().map(|line| line.rect).collect();
        let is_split = |rect: &[f64; 4]| rect[1] < from - EVEN && rect[3] > from + EVEN;
        let is_shut = |held: &TextBlock| held.clips || held.rows.len() > 1 && is_split(&held.rect);
        if texts.iter().any(is_split) || blocks.iter().any(is_shut) {
            return Ok(None);
        }
        let images = document.page_images(page);
        let mut done = None;
        let edit = self.redrawing(page, |ops| {
            done = found(ops, &images, &texts, &riders, push);
            done.as_ref()
                .map_or_else(Vec::new, |(held, _)| held.clone())
        })?;
        let Some((_, sink)) = done else {
            return Ok(None);
        };
        let riders = riders.iter().filter(|held| sink.bears(held.levels));
        let riders = riders.map(|held| held.sunk(page, by));
        Ok(Some(together(edit.into_iter().chain(riders).collect())))
    }

    pub(crate) fn grown_by(
        &mut self,
        edit: &Edit,
        push: &Push,
        fits: impl Fn(&Self) -> Result<bool, String>,
    ) -> Result<bool, String> {
        let Some(sink) = self.sinking(push)? else {
            return Ok(false);
        };
        if self.apply(sink.clone()).is_err() {
            return Ok(false);
        }
        let done = self.written(edit.clone());
        let own = self.last.clone().filter(|_| done.is_ok());
        let fits = own.is_some() && fits(self)?;
        if own.is_some() {
            self.back()?;
        }
        self.back()?;
        match own.filter(|_| fits) {
            Some(own) => self.apply(together(vec![sink, own])).map(|()| true),
            None => Ok(false),
        }
    }

    pub(crate) fn stretched(&mut self, edit: Edit) -> Result<(), String> {
        let stand = self.stand(&edit)?;
        let grown = self.widened(edit.clone())?;
        match (stand, grown) {
            (Some(stand), Some(by)) => self.trimmed(&edit, &stand, by),
            (Some(stand), None) => self.balanced(edit, &stand),
            _ => Ok(()),
        }
    }

    fn widened(&mut self, edit: Edit) -> Result<Option<f64>, String> {
        let room = self.room(&edit)?.filter(|room| room.wraps);
        self.written(edit.clone())?;
        let Some(room) = room else { return Ok(None) };
        let Some((wide, is_whole)) = self.too_wide(&room)? else {
            return Ok(None);
        };
        let rows = (wide / (room.right - room.left)).ceil() as usize;
        if rows > MOST {
            return Ok(None);
        }
        self.back()?;
        let first = if is_whole { rows.max(2) - 1 } else { 1 };
        for half in 2 * first..2 * (rows + MORE) {
            let by = half as f64 * room.size * LEAD / 2.0;
            let push = Push {
                page: room.page,
                from: room.floor,
                by,
                size: room.size,
            };
            if self.grown_by(&edit, &push, |desk| desk.is_in(&room, room.floor - by))? {
                return Ok(Some(by));
            }
        }
        self.written(edit).map(|()| None)
    }
}
