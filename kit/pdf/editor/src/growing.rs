use crate::carrier::Changes;
use crate::desk::Desk;
use crate::figures::{Figure, figures};
use crate::shows::shows;
use crate::spread::together;
use pdfcraft_content::Op;
use pdfcraft_engine::{Edit, TextBlock};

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
}

fn end_of(texts: &[[f64; 4]], forms: &[Figure], from: f64, by: f64, size: f64) -> Option<f64> {
    let texts = texts.iter().map(|rect| [rect[1], rect[3]]);
    let forms = forms.iter().filter(|form| !form.clips);
    let is_ground = |[low, high]: &[f64; 2]| *low < MARGIN && *high > from + EVEN;
    let forms = forms.map(Figure::levels).filter(|held| !is_ground(held));
    let mut below: Vec<[f64; 2]> = texts
        .chain(forms)
        .filter(|[low, _]| *low < from + EVEN)
        .collect();
    below.sort_by(|a, b| b[1].total_cmp(&a[1]));
    let mut end = from;
    for [low, high] in below {
        if end - high > by + size {
            return Some(end);
        }
        end = end.min(low);
    }
    (end - by > MARGIN).then_some(end)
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
    fn hindered(&self, page: usize) -> Result<Vec<[f64; 2]>, String> {
        let document = self.document()?;
        let pictures = document.page_images(page);
        let pictures = pictures.iter().map(|held| [held.rect[1], held.rect[3]]);
        let widgets = document.form.iter().flat_map(|field| &field.widgets);
        let widgets = widgets.filter(|held| held.page == Some(page));
        let notes = document.info.annotations.iter();
        let notes = notes
            .filter(|held| held.page == page)
            .map(|held| held.rect.map(f64::from));
        let rects = widgets.map(|held| held.rect).chain(notes);
        let rects = rects.map(|rect| [rect[1], rect[3]]);
        Ok(pictures.chain(rects).collect())
    }

    pub(crate) fn sinking(&mut self, push: &Push) -> Result<Option<Edit>, String> {
        let Push {
            page,
            from,
            by,
            size,
        } = *push;
        let fixed = self.hindered(page)?;
        let is_free = |to: f64| {
            !fixed
                .iter()
                .any(|[low, high]| *low < from && *high > to - by.max(0.0))
        };
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let lines = document.text_lines(page);
        let texts: Vec<[f64; 4]> = lines.iter().map(|line| line.rect).collect();
        let is_split = |rect: &[f64; 4]| rect[1] < from - EVEN && rect[3] > from + EVEN;
        let is_shut = |held: &TextBlock| held.clips || held.rows.len() > 1 && is_split(&held.rect);
        if texts.iter().any(is_split) || blocks.iter().any(is_shut) {
            return Ok(None);
        }
        let mut done = None;
        let edit = self.redrawing(page, |ops| {
            let forms = figures(ops);
            done = end_of(&texts, &forms, from, by.abs(), size)
                .filter(|_| !ops.iter().any(|op| op.is("sh")))
                .filter(|to| is_free(*to))
                .map(|to| Sink { from, to, by })
                .and_then(|sink| Some((sunk(ops, &forms, &sink)?, sink)));
            done.as_ref()
                .map_or_else(Vec::new, |(held, _)| held.clone())
        })?;
        let Some((edit, (_, sink))) = edit.zip(done) else {
            return Ok(None);
        };
        let links = document.links().iter();
        let links = links.filter(|link| link.page == page && sink.takes(link.rect[1]));
        let mut edits = vec![edit];
        edits.extend(links.map(|link| {
            let [left, low, right, high] = link.rect;
            Edit::SetLink {
                page,
                index: link.index,
                rect: Some([left, low - by, right, high - by]),
                action: None,
                style: None,
            }
        }));
        Ok(Some(together(edits)))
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
        self.apply(sink.clone())?;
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
