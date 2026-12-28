use deckcraft_engine::cmd::points::{slide_handles, slide_vertices};
use deckcraft_engine::cmd::xfrm_of;
use deckcraft_engine::geom::{Point, Xfrm};
use deckcraft_engine::model::Shape;
use deckcraft_engine::render::shape_geometry;
use deckcraft_engine::tools::{box_handles, wordart_handles};
use deckcraft_engine::{DocState, Session};
use serde_json::{Value, json};

use crate::frames::is_frame;

pub fn spot(point: Point) -> Value {
    json!([point.x, point.y])
}

pub fn spots(points: &[Point]) -> Value {
    points.iter().copied().map(spot).collect()
}

pub fn placed(place: &Xfrm) -> Value {
    json!({
        "x": place.x,
        "y": place.y,
        "w": place.w,
        "h": place.h,
        "rot": place.rot,
        "flipH": place.flip_h,
        "flipV": place.flip_v,
    })
}

fn points(session: &Session, state: &DocState, shape: &Shape) -> Value {
    let vertices = slide_vertices(&state.doc, &state.selection, shape);
    let handles = session.tool.edit_vertex.and_then(|(path, index)| {
        slide_handles(&state.doc, &state.selection, shape, path, index).map(|(into, out, at)| {
            json!({
                "at": spot(at),
                "in": into.map(spot),
                "out": out.map(spot),
                "path": path,
                "index": index,
            })
        })
    });
    json!({
        "vertices": vertices.iter().map(|path| spots(path)).collect::<Vec<_>>(),
        "chosen": handles,
    })
}

pub fn chosen(session: &Session, state: &DocState) -> Value {
    let editing = session.tool.editing_points(state);
    state
        .selection
        .shapes
        .iter()
        .filter_map(|id| state.shape(*id))
        .map(|shape| {
            let place = xfrm_of(&state.doc, &state.selection, shape);
            let turn = place.affine();
            let (corners, rotate) = box_handles(&place);
            let mut adjust: Vec<Point> = shape_geometry(shape, place.w, place.h)
                .handles
                .iter()
                .map(|handle| turn * handle.pos)
                .collect();
            adjust.extend(
                wordart_handles(&state.doc, &state.selection, shape, place.w, place.h)
                    .into_iter()
                    .map(|handle| turn * handle.pos),
            );
            json!({
                "id": shape.id,
                "name": shape.name,
                "kind": shape.kind_name(),
                "place": placed(&place),
                "corners": spots(&corners),
                "rotate": (!is_frame(shape)).then(|| spot(rotate)),
                "adjust": spots(&adjust),
                "line": shape.is_line(),
                "locked": shape.locked,
                "points": (editing == Some(shape.id)).then(|| points(session, state, shape)),
            })
        })
        .collect()
}

pub fn drawing(session: &Session) -> Value {
    let tool = &session.tool;
    json!({
        "tool": tool.kind,
        "sticky": tool.sticky,
        "dragging": tool.dragging(),
        "marquee": tool.marquee.map(|area| json!([area.x0, area.y0, area.x1, area.y1])),
        "preview": tool.preview.as_ref().map(placed),
        "guides": tool.guides,
        "ink": tool.ink_preview.iter().map(|(x, y, _)| json!([x, y])).collect::<Vec<_>>(),
        "path": spots(&tool.path_preview),
        "sites": spots(&tool.sites),
        "glue": tool.glue.map(spot),
        "painter": session.painter.is_some(),
        "animationPainter": session.anim_painter.is_some(),
    })
}
