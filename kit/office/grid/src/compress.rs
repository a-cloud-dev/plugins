use std::sync::Arc;

use gridcraft_engine::model::Image;
use serde_json::{Value as Json, json};

use crate::Editor;
use crate::cropped::{decoded, encoded, is_cut};

pub const COMPRESS: &str = "picture.compress";

const UNITS: f64 = 96.0;
const USUAL: f64 = 220.0;
const LEAST: f64 = 36.0;
const MOST: f64 = 1200.0;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn pixels(length: f64) -> u32 {
    length.round().max(1.0) as u32
}

fn packed(image: &Image, ppi: f64) -> Option<Vec<u8>> {
    let (mut picture, format) = decoded(&image.data)?;
    let need = |length: f32| f64::from(length) / UNITS * ppi;
    let [wide, high] = [picture.width(), picture.height()].map(f64::from);
    let less = (need(image.anchor.width) / wide).max(need(image.anchor.height) / high);
    if less < 1.0 {
        picture = picture.thumbnail_exact(pixels(wide * less), pixels(high * less));
    }
    let bytes = encoded(&picture, format)?;
    (is_cut(&image.data) || less < 1.0 && bytes.len() < image.data.len()).then_some(bytes)
}

impl Editor {
    pub(crate) fn compress(&mut self, params: &Json) -> Result<Json, String> {
        let ppi = params["ppi"].as_f64().unwrap_or(USUAL).clamp(LEAST, MOST);
        let deletes = params["deleteCropped"] != false;
        let (is_all, id) = (params["all"] == true, params["id"].as_u64());
        let group = self.begin(COMPRESS)?;
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        let place = document.sheet_index();
        let (mut pictures, mut left) = (0, 0);
        let book = Arc::make_mut(&mut document.wb);
        for (at, sheet) in book.sheets.iter_mut().enumerate() {
            let is_meant = |image: &Image| {
                let is_chosen = at == place && Some(u64::from(image.id)) == id;
                (is_all || is_chosen) && (deletes || !is_cut(&image.data))
            };
            if sheet.is_protected() || !sheet.images.iter().any(is_meant) {
                continue;
            }
            let images = Arc::make_mut(sheet).images.iter_mut();
            for image in images.filter(|image| is_meant(image)) {
                match packed(image, ppi) {
                    Some(bytes) => {
                        image.data = bytes.into();
                        pictures += 1;
                    }
                    None => left += usize::from(is_cut(&image.data)),
                }
            }
        }
        self.end(group, Ok(json!({ "pictures": pictures, "left": left })))
    }
}
