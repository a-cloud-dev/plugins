use crate::desk::Desk;
use crate::flow::flowing;
use crate::measures::shown;
use pdf_pages::hex;
use pdfcraft_engine::{TextBlock, TextLine};
use serde_json::{Value, json};

struct Told<'all> {
    font: &'all str,
    size: f64,
    bold: bool,
    italic: bool,
    color: [f64; 3],
    turned: f64,
    fixed: bool,
    unseen: bool,
}

impl<'all> Told<'all> {
    fn block(held: &'all TextBlock) -> Self {
        Self {
            font: &held.base_font,
            size: held.size,
            bold: held.bold,
            italic: held.italic,
            color: held.color,
            turned: held.rotation,
            fixed: held.clips,
            unseen: held.invisible,
        }
    }

    fn run(run: &'all TextLine, held: &'all TextBlock) -> Self {
        Self {
            font: &run.base_font,
            size: run.size,
            bold: run.bold,
            italic: run.italic,
            color: run.color,
            ..Self::block(held)
        }
    }
}

impl Desk {
    pub(crate) fn content(&self, page: usize) -> Result<Value, String> {
        let sheet = self.sheet(page)?;
        let document = self.document()?;
        let lines = document.text_lines(page);
        let told = |id: usize, text: String, lines: &str, rect: [f64; 4], held: &Told| {
            json!({
                "block": id,
                "text": text,
                "lines": lines,
                "box": shown(sheet, rect),
                "font": pdfcraft_engine::strip_subset_tag(held.font),
                "size": held.size,
                "bold": held.bold,
                "italic": held.italic,
                "color": hex(held.color.map(|part| part as f32)),
                "turned": held.turned,
                "fixed": held.fixed,
                "unseen": held.unseen,
            })
        };
        let mut blocks: Vec<Value> = Vec::new();
        let held = document.text_blocks(page);
        for (at, (block, cells)) in held.iter().zip(self.cells(page)?).enumerate() {
            let whole = Told::block(block);
            if cells.is_empty() {
                let text = flowing(block, &lines);
                blocks.push(told(at, text, &block.editor_text, block.rect, &whole));
            }
            for cell in cells {
                let first = lines.get(cell.run);
                let own = first.map_or(Told::block(block), |run| Told::run(run, block));
                let text = cell.text.trim().to_owned();
                let rows = match cell.many {
                    true => cell.lines,
                    false => text.clone(),
                };
                blocks.push(told(cell.id, text, &rows, cell.rect, &own));
            }
        }
        let pictures: Vec<Value> = document
            .page_images(page)
            .iter()
            .enumerate()
            .map(|(at, picture)| {
                json!({ "index": at, "box": shown(sheet, picture.visible_rect.unwrap_or(picture.rect)), "group": picture.is_form })
            })
            .collect();
        Ok(json!({ "blocks": blocks, "pictures": pictures }))
    }
}
