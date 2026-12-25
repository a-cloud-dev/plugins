use std::sync::Arc;

use wordcraft_engine::Session;
use wordcraft_engine::doc::para::{Float, ShapeKind, Wrap};
use wordcraft_engine::doc::picfx::PicFx;
use wordcraft_engine::doc::{Block, Document, InlineObject, Paragraph, Pos};
use wordcraft_engine::layout::display::{Draw, page_layers};
use wordcraft_engine::render::{RenderOptions, render_items};

const EDGE: f32 = 40.0;
const FINE: f32 = 2.0;
const MOST: f32 = 2400.0;

fn wants(object: &InlineObject) -> bool {
    match object {
        InlineObject::Graphic { .. } | InlineObject::Group { .. } => true,
        InlineObject::Shape { kind, .. } => *kind == ShapeKind::Freeform,
        _ => false,
    }
}

fn alone(document: &Document, object: &InlineObject) -> Option<Document> {
    let mut object = object.clone();
    let (w, h, _) = object.frame()?;
    if let Some(float) = object.float_mut() {
        float.wrap = Wrap::Inline;
        float.rel_w = None;
        float.rel_h = None;
    }
    let mut paragraph = Paragraph::new();
    paragraph
        .insert_object(0, object, &Default::default())
        .ok()?;
    let mut alone = document.clone();
    alone.body = vec![Arc::new(Block::Para(paragraph))];
    let page = &mut alone.last_section;
    let side = w.hypot(h) + 2.0 * EDGE;
    *page = Default::default();
    (page.page_w, page.page_h) = (side, side);
    page.margin_left = EDGE;
    page.margin_right = EDGE;
    page.margin_top = EDGE;
    page.margin_bottom = EDGE;
    Some(alone)
}

fn drawn(document: &Document, object: &InlineObject) -> Option<(Vec<u8>, f32, f32)> {
    let mut session = Session::new(alone(document, object)?);
    let layout = session.layout();
    let hit = layout.object(&Pos::body(0, 0), 0)?;
    let area = hit.bounds().expand(1.0);
    let fine = FINE.min(MOST / area.w.max(area.h));
    let page = layout.pages.get(hit.page)?;
    let options = RenderOptions::default();
    let layers = page_layers(&session.doc, page, &options.display);
    let items: Vec<Draw> = layers.into_iter().flat_map(|(_, layer)| layer).collect();
    let bytes = render_items(&session.doc, &items, area, fine, &options).to_png();
    (!bytes.is_empty()).then_some((bytes, area.w, area.h))
}

pub(crate) fn pictured(document: &Document) -> Option<Document> {
    let mut out = document.clone();
    let mut held = document.clone();
    let mut any = false;
    out.objects_mut(&wants, &mut |object| {
        let Some((bytes, w, h)) = drawn(document, object) else {
            return;
        };
        let float = object.frame().map(|(_, _, float)| Float {
            rot: 0.0,
            flip_h: false,
            flip_v: false,
            rel_w: None,
            rel_h: None,
            wrap_polygon: None,
            ..float.clone()
        });
        any = true;
        *object = InlineObject::Image {
            media: held.add_media(bytes, "png"),
            w,
            h,
            alt: object.alt_text().to_owned(),
            float: float.unwrap_or_default(),
            crop: [0.0; 4],
            fx: PicFx::default(),
            ole: None,
        };
    });
    out.media = held.media;
    any.then_some(out)
}
