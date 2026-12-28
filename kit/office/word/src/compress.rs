use std::collections::BTreeSet;

use serde_json::{Value, json};
use wordcraft_engine::cmd::objects::target_objects;
use wordcraft_engine::doc::{Document, InlineObject};
use wordcraft_geom::MAX_DECODED_BYTES;
use wordcraft_geom::picture::{decode, encode_jpeg, encode_png};

use crate::Editor;
use crate::originals::{kept, pictures_mut, recalled};

pub const COMPRESS: &str = "picture.compress";

const POINTS: f64 = 72.0;
const USUAL: f64 = 220.0;
const LEAST: f64 = 36.0;
const MOST: f64 = 1200.0;
const QUALITY: u8 = 85;
const JPEG: &[u8] = &[0xff, 0xd8];

type Place = (String, [u32; 6]);

struct Wish {
    ppi: f64,
    is_cut: bool,
}

struct Packed {
    bytes: Vec<u8>,
    ending: &'static str,
    crop: [f32; 4],
}

fn place(object: &InlineObject) -> Option<Place> {
    match object {
        InlineObject::Image {
            media,
            crop: [left, top, right, bottom],
            w,
            h,
            ole: None,
            ..
        } => Some((
            media.clone(),
            [left, top, right, bottom, w, h].map(|side| side.to_bits()),
        )),
        _ => None,
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn pixels(length: f64) -> u32 {
    length.round().max(1.0) as u32
}

fn packed(bytes: &[u8], sides: [f32; 6], wish: &Wish) -> Option<Packed> {
    let [left, top, right, bottom, w, h] = sides.map(f64::from);
    let away = [left, top, right, bottom].map(|side| side.max(0.0));
    let share = [1.0 - away[0] - away[2], 1.0 - away[1] - away[3]].map(|share| share.max(0.01));
    let mut picture = decode(bytes, MAX_DECODED_BYTES).ok()?;
    let is_cut = wish.is_cut && away.iter().any(|side| *side > 0.0);
    let mut crop = [left, top, right, bottom];
    let mut shown = share;
    if is_cut {
        let [wide, high] = [picture.width(), picture.height()].map(f64::from);
        let [x, y] = [away[0] * wide, away[1] * high].map(|start| pixels(start + 1.0) - 1);
        let [x, y] = [x.min(picture.width() - 1), y.min(picture.height() - 1)];
        picture = picture.crop_imm(x, y, pixels(share[0] * wide), pixels(share[1] * high));
        for (at, side) in crop.iter_mut().enumerate() {
            *side = side.min(0.0) / share[at % 2];
        }
        shown = [1.0, 1.0];
    }
    let need = |points: f64, share: f64| points.abs() / POINTS * wish.ppi / share;
    let [wide, high] = [picture.width(), picture.height()].map(f64::from);
    let less = (need(w, shown[0]) / wide).max(need(h, shown[1]) / high);
    if less < 1.0 {
        picture = picture.thumbnail_exact(pixels(wide * less), pixels(high * less));
    }
    let (bytes_now, ending) = if bytes.starts_with(JPEG) {
        let (plain, w, h) = (picture.to_rgb8(), picture.width(), picture.height());
        (encode_jpeg(&plain, w, h, QUALITY).ok()?, "jpeg")
    } else {
        (encode_png(&picture).ok()?, "png")
    };
    let is_worth_it = is_cut || less < 1.0 && bytes_now.len() < bytes.len();
    #[expect(clippy::cast_possible_truncation)]
    let crop = crop.map(|side| side as f32);
    is_worth_it.then_some(Packed {
        bytes: bytes_now,
        ending,
        crop,
    })
}

fn has_cut(sides: [f32; 6]) -> bool {
    sides[..4].iter().any(|side| *side > 0.0)
}

fn replaced(document: &mut Document, old: &Place, new: &(String, [f32; 4])) {
    let wants = |object: &InlineObject| place(object).as_ref() == Some(old);
    pictures_mut(document, &wants, &mut |object| {
        if let InlineObject::Image { media, crop, .. } = object {
            media.clone_from(&new.0);
            *crop = new.1;
        }
    });
}

impl Editor {
    fn meant(&mut self, is_all: bool) -> BTreeSet<Place> {
        if !is_all {
            let chosen = target_objects(&self.session, |object| place(object).is_some());
            return chosen.iter().filter_map(|(_, one)| place(one)).collect();
        }
        let mut places = BTreeSet::new();
        let mut look = |object: &mut InlineObject| places.extend(place(object));
        let mut document = self.session.doc.clone();
        pictures_mut(&mut document, &|one| place(one).is_some(), &mut look);
        places
    }

    fn forget(&mut self, places: &BTreeSet<Place>) {
        let all = self.meant(true);
        let others: BTreeSet<_> = all.difference(places).map(|(name, _)| name).collect();
        for (name, _) in places.iter().filter(|(name, _)| !others.contains(name)) {
            self.session.originals.remove(name);
            self.session.picture_looks.remove(name);
        }
    }

    pub(crate) fn compress(&mut self, params: &Value) -> Result<Value, String> {
        self.may_change_all(COMPRESS)?;
        let wish = Wish {
            ppi: params["ppi"].as_f64().unwrap_or(USUAL).clamp(LEAST, MOST),
            is_cut: params["deleteCropped"] != false,
        };
        recalled(&mut self.session, COMPRESS);
        let places = self.meant(params["all"] == true);
        if places.is_empty() {
            return Err("select a picture first".into());
        }
        self.session.checkpoint("Compress Pictures");
        let (mut before, mut after, mut left) = (0, 0, 0);
        for old in &places {
            let Some(bytes) = self.session.doc.media.get(&old.0).cloned() else {
                continue;
            };
            let sides = old.1.map(f32::from_bits);
            let Some(packed) = packed(&bytes, sides, &wish) else {
                left += usize::from(wish.is_cut && has_cut(sides));
                continue;
            };
            before += bytes.len();
            after += packed.bytes.len();
            let document = &mut self.session.doc;
            let name = document.add_media(packed.bytes, packed.ending);
            if let Some(original) = self.session.originals.get(&old.0).cloned()
                && !wish.is_cut
            {
                self.session.originals.insert(name.clone(), original);
            }
            replaced(document, old, &(name, packed.crop));
        }
        if wish.is_cut {
            self.forget(&places);
        }
        kept(&mut self.session, COMPRESS);
        self.session.touch();
        self.repaint = true;
        Ok(json!({ "value": {
            "pictures": places.len(), "before": before, "after": after, "left": left,
        } }))
    }
}
