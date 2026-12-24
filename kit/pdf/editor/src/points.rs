use crate::cells::{APART, Cell, STEP, is_marker};
use crate::desk::Desk;
use crate::letters::{around, words};
use crate::links::Place;
use pdfcraft_engine::{BlockStyle, TextBlock, TextLine};

const EVEN: f64 = 1.0;
const NEAR: f64 = 4.0;

fn apart(at: usize, held: &TextBlock, lines: &[TextLine]) -> Option<[Cell; 2]> {
    let mut all = Vec::new();
    for run in held.rows.iter().flatten() {
        let line = lines.get(*run)?;
        all.extend(words(line).into_iter().map(|word| (*run, line, word)));
    }
    let ((run, line, mark), rest) = all.split_first()?;
    let (first, own, start) = rest.first()?;
    let gap = start.rect[0] - mark.rect[2];
    if !is_marker(&mark.text) || gap < line.size * APART {
        return None;
    }
    let boxes: Vec<[f64; 4]> = rest.iter().map(|(_, _, word)| word.rect).collect();
    let rect = around(&boxes).filter(|rect| rect[0] > start.rect[0] - EVEN)?;
    let cell = |number: usize, run: usize, line: &TextLine, text: &str, rect| Cell {
        id: at + number * STEP,
        text: text.to_owned(),
        rect,
        run,
        lines: String::new(),
        many: false,
        level: line.baseline()[1],
        size: line.size,
    };
    Some([
        cell(1, *run, line, &mark.text, mark.rect),
        cell(2, *first, own, &start.text, rect),
    ])
}

fn column(blocks: &[TextBlock], mark: &Cell, right: f64) -> f64 {
    let near = mark.rect[0] - mark.size * NEAR..mark.rect[0] + EVEN;
    let own = blocks.iter().filter(|held| near.contains(&held.rect[0]));
    own.map(|held| held.rect[2]).fold(right, f64::max)
}

fn later(style: &BlockStyle, cut: usize) -> Option<BlockStyle> {
    let mut style = style.clone();
    for part in &mut style.ranges {
        part.range = part.range.start.checked_sub(cut)?..part.range.end.checked_sub(cut)?;
    }
    Some(style)
}

impl Desk {
    pub(crate) fn beside_its_mark(
        &mut self,
        (page, block, text): &Place,
        style: &BlockStyle,
    ) -> Result<bool, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(*page);
        let held = blocks.get(*block).filter(|held| held.rotation.abs() < 0.5);
        let lines = document.text_lines(*page);
        let Some([mark, words]) = held.and_then(|held| apart(*block, held, &lines)) else {
            return Ok(false);
        };
        let own = text.strip_prefix(mark.text.as_str());
        let own = own.map(str::trim_start).filter(|own| !own.is_empty());
        let plain = style.offset.is_none() && style.align.is_none() && style.size.is_none();
        let Some(own) = own.filter(|_| plain && style.bold.is_none() && style.family.is_none())
        else {
            return Ok(false);
        };
        let Some(mut style) = later(style, text.len() - own.len()) else {
            return Ok(false);
        };
        let [left, _, right, _] = words.rect;
        style
            .width
            .get_or_insert(column(&blocks, &mark, right) - left);
        let place = (*page, words.id, own.to_owned());
        let cells = [mark, words.clone()];
        Ok(self.alone(&place, &cells, &words, &style, false).is_ok())
    }
}
