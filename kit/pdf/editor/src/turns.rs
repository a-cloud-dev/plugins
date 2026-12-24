use crate::cells::is_cell;
use crate::desk::Desk;
use crate::flow::letters;
use pdfcraft_engine::{BlockStyle, Edit};

const NUDGES: u8 = 24;

impl Desk {
    pub(crate) fn once(&mut self, edit: Edit) -> Result<(), String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = &edit
        else {
            return self.apply(edit);
        };
        let place = (*page, *block, text.clone());
        if is_cell(*block) {
            return self.in_cell(&place, style);
        }
        if self.beside_its_mark(&place, style)? {
            return Ok(());
        }
        self.with_its_gaps(&edit)
    }

    pub(crate) fn turned(&mut self, edit: Edit) -> Result<(), String> {
        let Edit::EditTextBlock {
            page, block, text, ..
        } = &edit
        else {
            return self.apply(edit);
        };
        let place = (*page, *block, text.clone());
        let links = self.linked(&place)?;
        let lowered = self.raise_first(*page, *block, text)?;
        let room = self.room(&edit)?;
        let done = self.wrapping(edit, room, |desk, edit| match lowered {
            true => desk.set_whole(edit),
            false => desk.set(edit),
        });
        self.first = None;
        self.under.clear();
        done?;
        self.follow(&place, links)
    }

    fn set_whole(&mut self, edit: Edit) -> Result<(), String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = &edit
        else {
            return self.apply(edit);
        };
        let evened = self.frames.evened.get();
        let steps = if style.ranges.is_empty() { NUDGES } else { 1 };
        let wanted = letters([text.as_str()].into_iter());
        for step in 0..steps {
            let ranges = match step {
                0 => style.ranges.clone(),
                _ => self.nudged(*page, *block, text, step)?,
            };
            let nudged = Edit::EditTextBlock {
                page: *page,
                block: *block,
                text: text.clone(),
                style: BlockStyle {
                    ranges,
                    ..style.clone()
                },
            };
            self.frames.evened.set(evened);
            self.set(nudged)?;
            let blocks = self.document()?.text_blocks(*page);
            let mut texts = blocks.iter().map(|held| held.editor_text.as_str());
            if texts.any(|text| letters([text].into_iter()) == wanted) {
                return Ok(());
            }
            self.back()?;
        }
        self.frames.evened.set(evened);
        self.set(edit)
    }
}
