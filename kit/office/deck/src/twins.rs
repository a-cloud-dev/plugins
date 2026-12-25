use std::collections::BTreeSet;

use deckcraft_engine::fonts::missing_fonts;
use deckcraft_fonts::{FontDb, substitutes};
use office_bridge::twin;

use crate::Editor;

const OTHERWISE: &str = "Carlito";

fn drawn_by(family: &str) -> Option<&'static str> {
    twin(family).or_else(|| substitutes(family).is_empty().then_some(OTHERWISE))
}

impl Editor {
    pub fn lacks(&self) -> Vec<&'static str> {
        let Some(state) = self.state() else {
            return Vec::new();
        };
        let fonts = FontDb::global();
        let wanted: BTreeSet<_> = missing_fonts(&state.doc)
            .iter()
            .filter_map(|family| drawn_by(family))
            .collect();
        wanted
            .into_iter()
            .filter(|family| !fonts.has_family(family))
            .collect()
    }

    pub fn dress(&mut self, font: &[u8]) -> Result<(), String> {
        let plain = wordcraft_fonts::decode_font_file(font).map_err(|error| error.to_string())?;
        if FontDb::global().add_font(plain) > 0 {
            self.stamps.forget();
            if let Some(state) = self.session.active_mut() {
                state.revision += 1;
            }
        }
        Ok(())
    }
}
