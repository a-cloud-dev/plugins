use crate::sheet::letter_by_letter;
use pdfcraft_render::{PageRenderer, PageText, RenderConfig, RenderRequest, RequestKind, Tile};
use std::collections::BTreeMap;
use std::sync::Arc;

const LIGATURE: usize = 3;
const TEXTS_KEPT: usize = 400;

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct Drawer {
    bytes: Arc<Vec<u8>>,
    config: RenderConfig,
    renderer: PageRenderer,
    texts: BTreeMap<usize, Arc<PageText>>,
}

impl Drawer {
    pub fn new(bytes: Arc<Vec<u8>>, config: RenderConfig) -> Self {
        Self {
            renderer: PageRenderer::new(bytes.clone(), config.clone()),
            bytes,
            config,
            texts: BTreeMap::new(),
        }
    }

    pub fn pages(&self) -> usize {
        self.renderer.page_count()
    }

    pub fn draw(
        &mut self,
        page: usize,
        scale: f32,
        region: Option<Region>,
        quick: bool,
    ) -> Result<Picture, String> {
        let tile = region.map(|part| Tile {
            x: part.x,
            y: part.y,
            w: part.width,
            h: part.height,
        });
        let drawn = self.renderer.render(RenderRequest {
            page,
            kind: RequestKind::Pixels,
            tile,
            scale,
            preview: quick,
            ..RenderRequest::default()
        });
        match drawn.error {
            Some(error) => Err(error),
            None => Ok(Picture {
                width: drawn.width,
                height: drawn.height,
                pixels: drawn.rgba.to_vec(),
            }),
        }
    }

    pub(crate) fn text(&mut self, page: usize) -> Result<Arc<PageText>, String> {
        if let Some(known) = self.texts.get(&page) {
            return Ok(known.clone());
        }
        let text = read(&mut self.renderer, page)?;
        let text = self.spelt(page, &text).unwrap_or(text);
        if self.texts.len() >= TEXTS_KEPT {
            let farthest = self
                .texts
                .keys()
                .copied()
                .max_by_key(|known| known.abs_diff(page));
            farthest.map(|known| self.texts.remove(&known));
        }
        self.texts.insert(page, text.clone());
        Ok(text)
    }

    fn spelt(&self, page: usize, text: &PageText) -> Option<Arc<PageText>> {
        let is_line = |text: &str| text.chars().count() > LIGATURE;
        if !text.glyphs.iter().any(|glyph| is_line(&glyph.text)) {
            return None;
        }
        let bytes = letter_by_letter(self.bytes.clone(), page)?;
        let mut renderer = PageRenderer::new(Arc::new(bytes), self.config.clone());
        let spelt = read(&mut renderer, 0).ok()?;
        (signs(&spelt) == signs(text)).then_some(spelt)
    }
}

fn read(renderer: &mut PageRenderer, page: usize) -> Result<Arc<PageText>, String> {
    let read = renderer.render(RenderRequest {
        page,
        kind: RequestKind::Text,
        scale: 1.0,
        ..RenderRequest::default()
    });
    read.text
        .ok_or_else(|| read.error.unwrap_or_else(|| "no text".into()))
}

fn signs(text: &PageText) -> Vec<char> {
    let all = text.glyphs.iter().flat_map(|glyph| glyph.text.chars());
    let mut all: Vec<char> = all.filter(|sign| !sign.is_whitespace()).collect();
    all.sort_unstable();
    all
}
