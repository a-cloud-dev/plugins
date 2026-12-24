use crate::carrier::Spaces;
use crate::desk::Desk;
use crate::letters::words;
use crate::spread::{Aim, together};
use pdfcraft_engine::{BlockStyle, Edit, TextLine};

const SAME: f64 = 0.012;
const FARTHEST: f64 = 0.3;

fn gap(line: &TextLine) -> Option<f64> {
    let words = words(line);
    let pairs = words.iter().zip(words.iter().skip(1));
    let mut gaps: Vec<f64> = pairs.map(|(a, b)| b.rect[0] - a.rect[2]).collect();
    gaps.retain(|gap| (0.0..line.size).contains(gap));
    gaps.sort_by(f64::total_cmp);
    gaps.get(gaps.len() / 2).copied()
}

fn narrowest<'all>(lines: impl Iterator<Item = &'all TextLine>) -> Option<f64> {
    lines.filter_map(gap).reduce(f64::min)
}

fn is_plain(style: &BlockStyle) -> bool {
    style.ranges.is_empty()
        && style.family.is_none()
        && style.bold.is_none()
        && style.size.is_none()
        && style.scale.is_none()
        && style.char_spacing.is_none()
        && style.align.is_none()
}

impl Desk {
    fn gap_of(&self, edit: &Edit) -> Option<(Aim, f64)> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = edit
        else {
            return None;
        };
        let document = self.document().ok().filter(|_| is_plain(style))?;
        let blocks = document.text_blocks(*page);
        let held = blocks
            .get(*block)
            .filter(|held| held.rotation.abs() < 0.5)?;
        let lines = document.text_lines(*page);
        let own: Vec<&TextLine> = held.lines.iter().filter_map(|at| lines.get(*at)).collect();
        let first = own.first()?;
        let alike = |line: &&TextLine| line.font == first.font && line.size == first.size;
        let gap = narrowest(own.iter().copied());
        let gap = gap.or_else(|| narrowest(lines.iter().filter(alike)))?;
        let aim = Aim {
            page: *page,
            block: *block,
            text: text.clone(),
            left: held.rect[0] + style.offset.map_or(0.0, |[across, _]| across),
            width: 0.0,
        };
        Some((aim, gap))
    }

    pub(crate) fn with_its_gaps(&mut self, edit: &Edit) -> Result<(), String> {
        let before = self.gap_of(edit);
        self.turned(edit.clone())?;
        let (Some((aim, before)), Some(alone)) = (before, self.last.clone()) else {
            return Ok(());
        };
        let Some((now, size)) = self.gap_now(&aim) else {
            return Ok(());
        };
        let far = (before - now).abs();
        if far < size * SAME || far > size * FARTHEST {
            return Ok(());
        }
        self.back()?;
        let spaces = self.lacking_spaces(edit, before / size)?;
        let Some(blanks) = self.blanks(aim.page, &spaces)? else {
            return self.apply(alone);
        };
        self.apply(blanks.clone())?;
        let done = self.turned(edit.clone());
        let left = self.gap_now(&aim).map_or(far, |(gap, _)| before - gap);
        let own = self.last.clone().filter(|_| done.is_ok());
        if own.is_some() {
            self.back()?;
        }
        self.back()?;
        match own.filter(|_| left.abs() < far / 2.0) {
            Some(own) => self
                .apply(together(vec![blanks, own]))
                .or_else(|_| self.apply(alone)),
            None => self.apply(alone),
        }
    }

    fn lacking_spaces(&self, edit: &Edit, wide: f64) -> Result<Spaces, String> {
        let Edit::EditTextBlock { page, block, .. } = edit else {
            return Ok(Spaces::new());
        };
        let document = self.document()?;
        let blocks = document.text_blocks(*page);
        let lines = document.text_lines(*page);
        let held = blocks.get(*block).into_iter();
        let runs = held.flat_map(|held| held.lines.iter().filter_map(|at| lines.get(*at)));
        let mut names: Vec<String> = runs
            .map(|run| pdfcraft_engine::strip_subset_tag(&run.base_font).to_string())
            .collect();
        names.sort_unstable();
        names.dedup();
        Ok(names.into_iter().map(|name| (name, wide)).collect())
    }

    fn gap_now(&self, aim: &Aim) -> Option<(f64, f64)> {
        let document = self.document().ok()?;
        let blocks = document.text_blocks(aim.page);
        let (_, held) = aim.held(&blocks)?;
        let lines = document.text_lines(aim.page);
        let own = held.lines.iter().filter_map(|at| lines.get(*at));
        Some((narrowest(own)?, held.size.max(1.0)))
    }
}
