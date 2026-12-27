use serde_json::{Value, json};
use wordcraft_engine::cmd::objects::selected;
use wordcraft_engine::doc::InlineObject;
use wordcraft_geom::{MAX_DECODED_BYTES, picture::decode};

use crate::Editor;

pub const PICTURE: &str = "surface.picture";

const MOST: u32 = 1600;

impl Editor {
    pub(crate) fn picture(&self) -> Value {
        let Some((
            _,
            InlineObject::Image {
                crop, float, w, h, ..
            },
        )) = selected(&self.session)
        else {
            return json!({ "value": null });
        };
        let [left, top, right, bottom] = crop;
        json!({ "value": {
            "crop": [left, top, right, bottom],
            "size": [w, h],
            "turned": float.rot % 360.0 != 0.0,
            "flipped": [float.flip_h, float.flip_v],
        } })
    }

    pub fn whole_picture(&self, width: u32, height: u32) -> Option<Vec<u8>> {
        let Some((_, InlineObject::Image { media, float, .. })) = selected(&self.session) else {
            return None;
        };
        let bytes = self.session.doc.media.get(&media)?;
        let [width, height] = [width, height].map(|side| side.clamp(1, MOST));
        let mut drawn = decode(bytes, MAX_DECODED_BYTES)
            .ok()?
            .thumbnail_exact(width, height);
        if float.flip_h {
            drawn = drawn.fliph();
        }
        if float.flip_v {
            drawn = drawn.flipv();
        }
        Some(drawn.to_rgba8().into_raw())
    }
}
