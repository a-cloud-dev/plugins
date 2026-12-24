use crate::carrier::Changes;
use crate::cells::{Cell, is_cell};
use crate::desk::Desk;
use crate::flow::letters;
use crate::growing::Push;
use crate::room::{floor_of, is_beside, whole_cell};
use crate::rules::{Rule, rules};
use crate::spread::together;
use pdfcraft_engine::{Edit, TextBlock};

const EVEN: f64 = 1.0;
const WIDE: f64 = 2.0;
const LINE: f64 = 1.25;
const THIN: f64 = 0.3;
const MOST: usize = 24;

type Now = ([f64; 4], bool, Vec<usize>);

pub(crate) struct Stand {
    text: Vec<char>,
    page: usize,
    rect: [f64; 4],
    size: f64,
    floor: f64,
    gap: f64,
    beside: f64,
    in_table: bool,
}

impl Stand {
    fn low(&self, rect: [f64; 4]) -> f64 {
        if self.in_table {
            rect[1].min(self.beside)
        } else {
            rect[1]
        }
    }
}

fn in_table(cell: &Cell, floor: f64, bars: &[Rule]) -> bool {
    let [left, _, right, _] = cell.rect;
    let thin = cell.size * THIN;
    let lies = |bar: &Rule| bar.high - bar.low < thin && bar.from < right && bar.to > left;
    let stands = |bar: &Rule| bar.to - bar.from < thin && is_beside(cell, bar.low, bar.high);
    let is_floor = |bar: &Rule| lies(bar) && (bar.high - floor).abs() < EVEN;
    bars.iter().any(is_floor) && bars.iter().any(stands)
}

fn level_of(floor: f64, low: f64, others: &[[f64; 4]]) -> f64 {
    let is_split = |rect: &&[f64; 4]| rect[1] < floor && rect[3] > floor;
    let split = others.iter().filter(is_split).map(|rect| rect[3]);
    let level = split.fold(floor, f64::max);
    if level <= low { level } else { floor }
}

impl Desk {
    pub(crate) fn bars(&self, page: usize) -> Result<Vec<Rule>, String> {
        let mut bars = Vec::new();
        self.redrawing(page, |ops| {
            bars = rules(ops);
            Changes::new()
        })?;
        Ok(bars)
    }

    pub(crate) fn stand(&self, edit: &Edit) -> Result<Option<Stand>, String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = edit
        else {
            return Ok(None);
        };
        if is_cell(*block) || style.offset.is_some() {
            return Ok(None);
        }
        let document = self.document()?;
        let (blocks, lines) = (document.text_blocks(*page), document.text_lines(*page));
        let own = blocks.get(*block);
        let own = own.filter(|held| held.rotation.abs() < 0.5 && !held.invisible && !held.clips);
        let last = own.and_then(|held| lines.get(*held.lines.last()?));
        let Some((own, last)) = own.zip(last) else {
            return Ok(None);
        };
        let others = lines.iter().enumerate();
        let others = others.filter(|(at, _)| !own.lines.contains(at));
        let others: Vec<[f64; 4]> = others.map(|(_, line)| line.rect).collect();
        let cell = whole_cell(*block, own, last);
        let bars = self.bars(*page)?;
        let solid = self.solid(*page)?.into_iter();
        let mut below: Vec<[f64; 4]> = solid.filter(|rect| rect[3] < own.rect[1] + EVEN).collect();
        below.extend(&others);
        let floor = floor_of(&cell, own.rect[2], &below, &bars);
        let floor = level_of(floor, own.rect[1], &others);
        let beside = others.iter().filter(|rect| {
            let middle = f64::midpoint(rect[1], rect[3]);
            middle > floor && middle < own.rect[3]
        });
        let beside = beside.map(|rect| rect[1]).fold(f64::MAX, f64::min);
        let in_table = in_table(&cell, floor, &bars);
        let is_apart = |held: &TextBlock| {
            let is_aside = held.rect[0] > own.rect[2] || held.rect[2] < own.rect[0];
            held.rows.len() > 1 && held.rect[3] < floor + EVEN && is_aside
        };
        if !in_table && beside < f64::MAX && blocks.iter().any(is_apart) {
            return Ok(None);
        }
        let low = if in_table {
            own.rect[1].min(beside)
        } else {
            own.rect[1]
        };
        Ok((floor > 0.0 && low >= floor - EVEN).then(|| Stand {
            text: letters([text.as_str()].into_iter()),
            page: *page,
            rect: own.rect,
            size: own.size,
            floor,
            gap: (low - floor).max(0.0),
            beside,
            in_table,
        }))
    }

    fn now(&self, stand: &Stand) -> Result<Option<Now>, String> {
        let blocks = self.document()?.text_blocks(stand.page);
        let is_there = |rect: [f64; 4]| {
            let is_over = rect[0] < stand.rect[2] + EVEN && rect[2] > stand.rect[0] - EVEN;
            is_over && (rect[3] - stand.rect[3]).abs() < stand.size * THIN
        };
        let mut there = blocks.iter().filter(|held| is_there(held.rect));
        let is_whole = |text: &str| letters([text].into_iter()) == stand.text;
        let whole = there.clone().find(|held| is_whole(&held.editor_text));
        let any = there.next().map(|held| (held.rect, false, Vec::new()));
        Ok(whole
            .map(|held| (held.rect, true, held.lines.clone()))
            .or(any))
    }

    fn is_still(&self, stand: &Stand, own: &[usize]) -> Result<bool, String> {
        let is_floor = |high: f64| (high - stand.floor).abs() < EVEN;
        let lines = self.document()?.text_lines(stand.page);
        let mut texts = lines.iter().enumerate();
        let bars = self.bars(stand.page)?;
        Ok(
            texts.any(|(at, line)| !own.contains(&at) && is_floor(line.rect[3]))
                || bars.iter().any(|bar| is_floor(bar.high))
                || self.solid(stand.page)?.iter().any(|rect| is_floor(rect[3])),
        )
    }

    pub(crate) fn balanced(&mut self, edit: Edit, stand: &Stand) -> Result<(), String> {
        let Some((rect, is_whole, own)) = self.now(stand)? else {
            return Ok(());
        };
        if !self.is_still(stand, &own)? {
            return Ok(());
        }
        let low = stand.low(rect);
        let wanted = stand.gap.min(stand.size * WIDE);
        let by = wanted - (low - stand.floor);
        if is_whole && by < -EVEN {
            let is_row = stand.in_table && stand.gap < stand.size * WIDE;
            return if is_row {
                self.drawn_up(stand, by)
            } else {
                Ok(())
            };
        }
        if by <= EVEN {
            return Ok(());
        }
        let step = stand.size * LINE / 2.0;
        let (first, count) = if is_whole { (by, 1) } else { (step, MOST) };
        self.back()?;
        for more in 0..count {
            if self.pushed_by(&edit, stand, first + more as f64 * step)? {
                return Ok(());
            }
        }
        self.written(edit)
    }

    pub(crate) fn trimmed(&mut self, edit: &Edit, stand: &Stand, by: f64) -> Result<(), String> {
        let kept = self.last.clone();
        let Some((kept, (rect, true, _))) = kept.zip(self.now(stand)?) else {
            return Ok(());
        };
        let less = by - (stand.low(rect) - (stand.floor - by) - stand.gap);
        if less > by - EVEN || less <= EVEN || !stand.in_table {
            return Ok(());
        }
        self.back()?;
        if self.pushed_by(edit, stand, less)? {
            return Ok(());
        }
        self.apply(kept)
    }

    fn pushed_by(&mut self, edit: &Edit, stand: &Stand, by: f64) -> Result<bool, String> {
        let push = Push {
            page: stand.page,
            from: stand.floor,
            by,
            size: stand.size,
        };
        self.grown_by(edit, &push, |desk| {
            let now = desk.now(stand)?;
            let holds = |(rect, is_whole, _): Now| is_whole && rect[1] >= stand.floor - by - EVEN;
            Ok(now.is_some_and(holds))
        })
    }

    fn drawn_up(&mut self, stand: &Stand, by: f64) -> Result<(), String> {
        let push = Push {
            page: stand.page,
            from: stand.floor,
            by,
            size: stand.size,
        };
        let own = self.last.clone();
        let Some((own, rise)) = own.zip(self.sinking(&push)?) else {
            return Ok(());
        };
        self.back()?;
        let both = together(vec![own.clone(), rise]);
        self.apply(both).or_else(|_| self.apply(own))
    }
}
