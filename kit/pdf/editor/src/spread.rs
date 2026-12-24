use crate::answers;
use crate::desk::Desk;
use crate::flow::{EVEN, letters};
use crate::paper::{How, Paper, fixed, lacking};
use pdfcraft_engine::{BlockStyle, Edit, TextBlock};

const ROUND: f64 = 0.05;
const SLIGHT: f64 = 0.02;
const TRIES: usize = 6;

pub(crate) struct Aim {
    pub page: usize,
    pub block: usize,
    pub text: String,
    pub left: f64,
    pub width: f64,
}

impl Aim {
    pub(crate) fn held<'all>(&self, blocks: &'all [TextBlock]) -> Option<(usize, &'all TextBlock)> {
        let wanted = letters([self.text.as_str()].into_iter());
        blocks
            .iter()
            .enumerate()
            .filter(|(_, held)| (held.rect[0] - self.left).abs() < EVEN)
            .filter(|(_, held)| letters([held.editor_text.as_str()].into_iter()) == wanted)
            .min_by_key(|(at, _)| at.abs_diff(self.block))
    }
}

impl Desk {
    pub(crate) fn laid(&mut self, edit: &Edit, aim: &Aim) -> Result<(), String> {
        if self.holds(edit, aim)? {
            return Ok(());
        }
        match self.steady(edit, aim, false)? {
            Some(_) => Ok(()),
            None => self.apply(edit.clone()),
        }
    }

    fn steady(&mut self, edit: &Edit, aim: &Aim, even: bool) -> Result<Option<Edit>, String> {
        let missing = Vec::new();
        let mut how = How { even, missing };
        while let Some(fixed) = self.fixed(edit, &how)? {
            match self.apply(fixed.clone()).map_err(|error| lacking(&error)) {
                Ok(()) if self.is_one(aim) => return Ok(Some(fixed)),
                Ok(()) => {
                    self.back()?;
                    break;
                }
                Err(Some(lacks)) if !how.missing.contains(&lacks) => how.missing.push(lacks),
                Err(_) => break,
            }
        }
        Ok(None)
    }

    fn fixed(&self, edit: &Edit, how: &How) -> Result<Option<Edit>, String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = edit
        else {
            return Ok(None);
        };
        let formed = style.family.is_some() || style.bold.is_some() || !style.ranges.is_empty();
        let document = self.document()?;
        let blocks = document.text_blocks(*page);
        let held = blocks.get(*block).filter(|_| !formed);
        Ok(held.map(|held| Edit::EditTextBlock {
            page: *page,
            block: *block,
            text: text.clone(),
            style: BlockStyle {
                ranges: fixed(text, held, &document.text_lines(*page), how),
                ..style.clone()
            },
        }))
    }

    pub(crate) fn spread(&mut self, ragged: &Edit, aim: &Aim) -> Result<(), String> {
        let Some(first) = self.steady(ragged, aim, true)? else {
            return self.apply(ragged.clone());
        };
        let free = self.free(aim)?;
        if free.iter().all(|wide| *wide == 0.0) {
            return Ok(());
        }
        let before = self.whole(aim.page)?;
        for lent in [false, true] {
            let mut wide = free.clone();
            for _ in 0..TRIES {
                let Some(even) = self.stretch(aim, &wide, lent)? else {
                    return Ok(());
                };
                self.back()?;
                if !self.holds(&together(vec![first.clone(), even]), aim)? {
                    self.apply(first.clone())?;
                    break;
                }
                let left = self.free(aim)?;
                if left.iter().all(|wide| wide.abs() < SLIGHT) && self.whole(aim.page)? == before {
                    return Ok(());
                }
                self.back()?;
                self.apply(first.clone())?;
                if left.len() != wide.len() || (!lent && total(&left) > total(&wide) / 2.0) {
                    break;
                }
                wide.iter_mut()
                    .zip(left)
                    .for_each(|(wide, left)| *wide += left);
            }
        }
        Ok(())
    }

    fn free(&self, aim: &Aim) -> Result<Vec<f64>, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(aim.page);
        let lines = document.text_lines(aim.page);
        let paper = aim
            .held(&blocks)
            .and_then(|(_, held)| Paper::of(held, &lines));
        Ok(paper.map_or_else(Vec::new, |paper| paper.free(aim.left + aim.width)))
    }

    pub(crate) fn holds(&mut self, edit: &Edit, aim: &Aim) -> Result<bool, String> {
        if self.apply(edit.clone()).is_err() {
            return Ok(false);
        }
        if self.is_one(aim) {
            return Ok(true);
        }
        self.back()?;
        Ok(false)
    }

    fn stretch(&self, aim: &Aim, wide: &[f64], lent: bool) -> Result<Option<Edit>, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(aim.page);
        let lines = document.text_lines(aim.page);
        Ok(aim.held(&blocks).and_then(|(block, held)| {
            let paper = Paper::of(held, &lines)?;
            Some(Edit::EditTextBlock {
                page: aim.page,
                block,
                style: BlockStyle {
                    width: Some(aim.width + ROUND),
                    ranges: paper.stretched(wide, lent),
                    ..BlockStyle::default()
                },
                text: paper.text,
            })
        }))
    }

    fn whole(&self, page: usize) -> Result<Vec<char>, String> {
        let blocks = self.document()?.text_blocks(page);
        Ok(letters(blocks.iter().map(|held| held.editor_text.as_str())))
    }

    fn is_one(&self, aim: &Aim) -> bool {
        self.document()
            .is_ok_and(|document| aim.held(&document.text_blocks(aim.page)).is_some())
    }

    pub(crate) fn back(&mut self) -> Result<(), String> {
        self.session
            .undo(self.doc)
            .map(|_| ())
            .map_err(|error| answers::trouble(&error))
    }
}

fn total(wide: &[f64]) -> f64 {
    wide.iter().map(|wide| wide.abs()).sum()
}

pub(crate) fn together(edits: Vec<Edit>) -> Edit {
    Edit::Batch {
        label: "text".into(),
        edits,
    }
}
