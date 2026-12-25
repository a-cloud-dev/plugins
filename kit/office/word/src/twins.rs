use std::collections::BTreeSet;

use office_bridge::twin;
use wordcraft_engine::doc::{CharProps, StoryRef};
use wordcraft_fonts::{FontDb, decode_font_file};

use crate::Editor;

impl Editor {
    fn worn(&self) -> BTreeSet<&'static str> {
        let document = &self.session.doc;
        let plain = CharProps::default();
        let parts = document.parts.keys().map(|id| StoryRef::Part(*id));
        std::iter::once(StoryRef::Body)
            .chain(parts)
            .flat_map(|story| {
                let paths = document.para_paths(story).into_iter();
                paths.filter_map(move |path| document.para(story, &path))
            })
            .flat_map(|paragraph| {
                let runs = paragraph.run_ranges().map(|(_, own)| own);
                let style = paragraph.props.style.as_deref();
                runs.chain(std::iter::once(&plain))
                    .filter_map(|own| twin(&document.styles.resolve_char_in(style, None, own).font))
                    .collect::<BTreeSet<_>>()
            })
            .collect()
    }

    pub fn lacks(&self) -> Vec<&'static str> {
        let fonts = FontDb::global();
        self.worn()
            .into_iter()
            .filter(|family| !fonts.has_family(family))
            .collect()
    }

    pub fn dress(&mut self, font: &[u8]) -> Result<(), String> {
        let plain = decode_font_file(font).map_err(|error| error.to_string())?;
        if FontDb::global().add_document_fonts(vec![(plain, String::new())]) > 0 {
            self.session.relayout();
            self.repaint = true;
        }
        Ok(())
    }
}
