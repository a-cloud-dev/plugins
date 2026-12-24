use deckcraft_engine::model::text::RunKind;
use deckcraft_engine::model::{Presentation, Shape, ShapeKind, Slide, TextBody};

const START: u64 = 0xcbf2_9ce4_8422_2325;
const STEP: u64 = 0x0100_0000_01b3;

pub struct Mark(u64);

impl Default for Mark {
    fn default() -> Self {
        Self(START)
    }
}

impl Mark {
    pub fn bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(STEP);
        }
    }

    fn number(&mut self, number: usize) {
        self.bytes(&(number as u64).to_le_bytes());
    }

    pub fn done(&self) -> u64 {
        self.0
    }

    fn text(&mut self, body: &TextBody) {
        for paragraph in &body.paragraphs {
            for run in &paragraph.runs {
                match run.kind {
                    RunKind::Text => self.bytes(run.text.as_bytes()),
                    RunKind::Break => self.bytes(&[11]),
                    _ => self.bytes(&[12]),
                }
            }
            self.bytes(&[10]);
        }
    }

    pub fn shapes(&mut self, shapes: &[Shape]) {
        self.number(shapes.len());
        for shape in shapes {
            self.bytes(&shape.id.0.to_le_bytes());
            if let Some(body) = shape.text.as_ref().filter(|body| !blank(body)) {
                self.text(body);
            }
            if let ShapeKind::Table(table) = &shape.kind {
                self.number(table.rows.len());
                for cell in table.rows.iter().flat_map(|row| &row.cells) {
                    self.text(&cell.text);
                }
            }
            self.shapes(shape.children());
        }
    }

    pub fn slide(&mut self, slide: &Slide) {
        self.shapes(&slide.shapes);
        if !blank(&slide.notes) {
            self.text(&slide.notes);
        }
        self.number(slide.comments.len());
    }
}

fn blank(body: &TextBody) -> bool {
    body.paragraphs.iter().all(|one| one.runs.is_empty())
}

pub fn look(slide: &Slide) -> u64 {
    let mut mark = Mark::default();
    mark.slide(slide);
    mark.done()
}

pub fn mark(document: &Presentation) -> u64 {
    let mut mark = Mark::default();
    mark.number(document.slides.len());
    for slide in &document.slides {
        mark.slide(slide);
    }
    for master in &document.masters {
        mark.number(master.layouts.len());
    }
    mark.done()
}
