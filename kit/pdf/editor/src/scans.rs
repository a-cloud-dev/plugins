use crate::desk::Desk;
use crate::measures::{Area, Point, point};
use crate::orders::Reach;
use crate::steps::What;
use pdf_pages::Changes;
use pdfcraft_engine::Edit;
use pdfcraft_engine::scan_clean::ScanCleanSettings;
use pdfcraft_ocr::PlacedWord;
use pdfcraft_render::PageInfo;
use serde::Deserialize;
use serde_json::{Value, json};

const LARGE: f64 = 0.4;
const FEW: usize = 40;
const READER: &str = "tesseract";

#[derive(Deserialize)]
pub struct ReadWord {
    text: String,
    #[serde(rename = "box")]
    area: Area,
    sure: f32,
}

#[derive(Deserialize)]
pub struct ReadPage {
    page: usize,
    #[serde(default)]
    turn: i64,
    #[serde(default)]
    lean: f64,
    words: Vec<ReadWord>,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum ScanOrder {
    Lay { pages: Vec<ReadPage> },
    Straighten { pages: Vec<LeaningPage> },
}

#[derive(Deserialize)]
pub struct LeaningPage {
    page: usize,
    lean: f64,
}

fn upright(sheet: &PageInfo, turn: i64, [x, y]: Point) -> Point {
    let (width, height) = (f64::from(sheet.width), f64::from(sheet.height));
    let held = match turn.rem_euclid(360) {
        90 => [y, height - x],
        180 => [width - x, height - y],
        270 => [width - y, x],
        _ => [x, y],
    };
    point(sheet, held)
}

fn leaning(sheet: &PageInfo, turn: i64, lean: f64, [x, y]: Point) -> Point {
    let (mut wide, mut tall) = (f64::from(sheet.width), f64::from(sheet.height));
    if turn.rem_euclid(180) != 0 {
        (wide, tall) = (tall, wide);
    }
    let (sine, cosine) = lean.to_radians().sin_cos();
    let (right, low) = (x - wide / 2.0, y - tall / 2.0);
    [
        right * cosine - low * sine + wide / 2.0,
        right * sine + low * cosine + tall / 2.0,
    ]
}

fn placed(sheet: &PageInfo, (turn, lean): (i64, f64), word: ReadWord) -> PlacedWord {
    let [x, y, width, height] = word.area;
    let corner = |across: f64, down: f64| {
        upright(
            sheet,
            turn,
            leaning(sheet, turn, lean, [x + across, y + down]),
        )
    };
    let (origin, along, above) = (corner(0.0, height), corner(width, height), corner(0.0, 0.0));
    PlacedWord {
        text: word.text,
        origin,
        across: [along[0] - origin[0], along[1] - origin[1]],
        up: [above[0] - origin[0], above[1] - origin[1]],
        confidence: Some(word.sure),
        source: READER.into(),
    }
}

impl ScanOrder {
    pub fn edit(self, desk: &Desk) -> Result<Edit, String> {
        let pages = match self {
            Self::Lay { pages } => pages,
            Self::Straighten { pages } => return desk.straightened(&pages),
        };
        let mut edits = Vec::new();
        for ReadPage {
            page,
            turn,
            lean,
            words,
        } in pages
        {
            if desk.letters(page, true)? > 0 {
                continue;
            }
            let sheet = desk.sheet(page)?;
            let words: Vec<PlacedWord> = words
                .into_iter()
                .filter(|word| !word.text.trim().is_empty())
                .map(|word| placed(sheet, (turn, lean), word))
                .collect();
            if words.is_empty() {
                continue;
            }
            edits.push(Edit::AddOcrText { page, words });
            if turn.rem_euclid(360) != 0 {
                let pages = vec![page];
                edits.push(Edit::RotatePages {
                    pages,
                    degrees: turn,
                });
            }
        }
        Ok(Edit::Batch {
            label: "text".into(),
            edits,
        })
    }
}

fn area([left, low, right, high]: [f64; 4]) -> f64 {
    (right - left).abs() * (high - low).abs()
}

fn turned(sheet: &PageInfo, lean: f64) -> String {
    let [x, y] = point(
        sheet,
        [f64::from(sheet.width) / 2.0, f64::from(sheet.height) / 2.0],
    );
    let (sine, cosine) = lean.to_radians().sin_cos();
    let right = x - x * cosine + y * sine;
    let up = y - x * sine - y * cosine;
    format!(
        "q {cosine:.6} {sine:.6} {:.6} {cosine:.6} {right:.4} {up:.4} cm\n",
        -sine
    )
}

impl Desk {
    fn straightened(&self, pages: &[LeaningPage]) -> Result<Edit, String> {
        let mut edits = Vec::new();
        for held in pages {
            let begin = turned(self.sheet(held.page)?, held.lean);
            let edit = self.redrawing(held.page, |ops| match ops {
                [first, .., last] => vec![
                    (first.span.start..first.span.start, begin),
                    (last.span.end..last.span.end, "\nQ\n".into()),
                ],
                _ => Changes::new(),
            })?;
            edits.extend(edit);
        }
        if edits.is_empty() {
            return Err("no page can be straightened".into());
        }
        Ok(Edit::Batch {
            label: "scan".into(),
            edits,
        })
    }

    pub(crate) fn clean(&mut self, told: Value) -> Result<Value, String> {
        let pages: Vec<usize> =
            serde_json::from_value(told["pages"].clone()).map_err(|error| error.to_string())?;
        let before = self.stamp()?;
        let report = self
            .session
            .enhance_scanned_pages(self.doc, &pages, ScanCleanSettings::default())
            .map_err(|error| crate::answers::trouble(&error))?;
        self.noted(What::Order(told, None), None, before)?;
        let mut done = self.settled(before, Reach::Every)?;
        done["cleaned"] = json!(report.pages);
        Ok(done)
    }

    fn letters(&self, page: usize, hidden: bool) -> Result<usize, String> {
        let blocks = self.document()?.text_blocks(page);
        let own = blocks.iter().filter(|held| held.invisible == hidden);
        Ok(own.map(|held| held.editor_text.chars().count()).sum())
    }

    pub(crate) fn scans(&self) -> Result<Value, String> {
        let document = self.document()?;
        let mut found = Vec::new();
        for page in 0..document.info.pages.len() {
            let sheet = self.sheet(page)?;
            let whole = f64::from(sheet.width) * f64::from(sheet.height);
            let pictures = document.page_images(page);
            let boxes = pictures
                .iter()
                .map(|picture| area(picture.visible_rect.unwrap_or(picture.rect)));
            if boxes.fold(0.0, f64::max) < whole * LARGE {
                continue;
            }
            if self.letters(page, false)? < FEW {
                found.push(json!({ "page": page, "read": self.letters(page, true)? > 0 }));
            }
        }
        Ok(json!(found))
    }
}
