use crate::model::{Geometry, Point};
use crate::xml::Element;

const ROTATION_UNIT: f64 = 60_000.0;

fn int(element: &Element, key: &str) -> Option<i64> {
    element.attr(key)?.parse().ok()
}

pub fn xfrm_of(shape: &Element) -> Option<&Element> {
    match shape.local_name() {
        "graphicFrame" => shape.child("xfrm"),
        "grpSp" => shape.child("grpSpPr")?.child("xfrm"),
        _ => shape.child("spPr")?.child("xfrm"),
    }
}

pub fn read_geometry(shape: &Element) -> Option<Geometry> {
    let xfrm = xfrm_of(shape)?;
    let off = xfrm.child("off")?;
    let ext = xfrm.child("ext")?;
    Some(Geometry {
        x: int(off, "x")?,
        y: int(off, "y")?,
        cx: int(ext, "cx")?,
        cy: int(ext, "cy")?,
        rotation: int(xfrm, "rot")
            .filter(|r| *r != 0)
            .map(|r| r as f64 / ROTATION_UNIT),
        flip_h: (xfrm.attr("flipH") == Some("1")).then_some(true),
        flip_v: (xfrm.attr("flipV") == Some("1")).then_some(true),
    })
}

pub fn line_points(geometry: &Geometry) -> (Point, Point) {
    let (x2, y2) = (geometry.x + geometry.cx, geometry.y + geometry.cy);
    let start_x = if geometry.flip_h == Some(true) {
        x2
    } else {
        geometry.x
    };
    let end_x = if geometry.flip_h == Some(true) {
        geometry.x
    } else {
        x2
    };
    let start_y = if geometry.flip_v == Some(true) {
        y2
    } else {
        geometry.y
    };
    let end_y = if geometry.flip_v == Some(true) {
        geometry.y
    } else {
        y2
    };
    (
        Point {
            x: start_x,
            y: start_y,
        },
        Point { x: end_x, y: end_y },
    )
}
