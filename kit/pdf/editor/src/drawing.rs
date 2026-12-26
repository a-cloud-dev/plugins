use crate::comments::{Figure, Line, Look, Part};
use crate::desk::Desk;
use crate::measures::{Area, Point, area, point, quad};
use pdfcraft_engine::{Edit, LineEnding, Markup, NewAnnotation, Shape, StampKind, Style};

pub(crate) fn added(
    desk: &Desk,
    page: usize,
    shape: Shape,
    style: Style,
    contents: String,
) -> Edit {
    Edit::AddAnnotation(NewAnnotation {
        page,
        shape,
        style,
        contents,
        author: desk.person.clone(),
    })
}

pub(crate) fn together(mut edits: Vec<Edit>, label: &str) -> Result<Edit, String> {
    match edits.len() {
        0 => Err("nothing is selected".into()),
        1 => Ok(edits.remove(0)),
        _ => Ok(Edit::Batch {
            label: label.into(),
            edits,
        }),
    }
}

pub(crate) fn marked(
    desk: &Desk,
    kind: Line,
    parts: &[Part],
    text: &str,
    look: &Look,
) -> Result<Edit, String> {
    let kind = match kind {
        Line::Highlight => Markup::Highlight,
        Line::Underline => Markup::Underline,
        Line::Strike => Markup::StrikeOut,
        Line::Squiggly => Markup::Squiggly,
    };
    let mut edits = Vec::new();
    for part in parts.iter().filter(|part| !part.boxes.is_empty()) {
        let sheet = desk.sheet(part.page)?;
        let quads = part.boxes.iter().map(|place| quad(sheet, *place)).collect();
        edits.push(added(
            desk,
            part.page,
            Shape::TextMarkup { kind, quads },
            look.style(),
            text.into(),
        ));
    }
    together(edits, "Highlight")
}

pub(crate) fn replaced(
    desk: &Desk,
    page: usize,
    boxes: &[Area],
    text: String,
) -> Result<Edit, String> {
    let sheet = desk.sheet(page)?;
    let look = Look {
        color: "#c62828".into(),
        ..Look::default()
    };
    Ok(Edit::ReplaceText {
        page,
        quads: boxes.iter().map(|place| quad(sheet, *place)).collect(),
        text,
        author: desk.person.clone(),
        strike: look.style(),
        caret: look.style(),
    })
}

pub(crate) fn stamped(
    desk: &Desk,
    page: usize,
    place: Area,
    stamp: &str,
    look: &Look,
) -> Result<Edit, String> {
    let kind = StampKind::from_name(stamp.as_bytes()).ok_or("no such stamp")?;
    let by = stamp
        .contains("Dyn")
        .then(|| desk.session.stamp_by_line(&desk.person));
    let shape = Shape::Stamp {
        rect: area(desk.sheet(page)?, place),
        stamp: kind,
        by,
    };
    Ok(added(desk, page, shape, look.style(), String::new()))
}

pub(crate) fn lines(
    desk: &Desk,
    page: usize,
    strokes: Vec<Vec<Point>>,
) -> Result<Vec<Vec<Point>>, String> {
    let sheet = desk.sheet(page)?;
    Ok(strokes
        .into_iter()
        .map(|stroke| stroke.into_iter().map(|at| point(sheet, at)).collect())
        .collect())
}

pub(crate) fn drawn(
    desk: &Desk,
    page: usize,
    figure: Figure,
    points: &[Point],
) -> Result<Shape, String> {
    let sheet = desk.sheet(page)?;
    let vertices: Vec<Point> = points.iter().map(|at| point(sheet, *at)).collect();
    let (Some(from), Some(to)) = (vertices.first().copied(), vertices.last().copied()) else {
        return Err("the shape has no points".into());
    };
    let rect = [
        from[0].min(to[0]),
        from[1].min(to[1]),
        from[0].max(to[0]),
        from[1].max(to[1]),
    ];
    let none = LineEnding::None;
    Ok(match figure {
        Figure::Rectangle => Shape::Rectangle { rect },
        Figure::Oval => Shape::Oval { rect },
        Figure::Line => Shape::Line {
            from,
            to,
            start: none,
            end: none,
        },
        Figure::Arrow => Shape::Line {
            from,
            to,
            start: none,
            end: LineEnding::OpenArrow,
        },
        Figure::Polygon => Shape::Polygon {
            vertices,
            cloud: false,
        },
        Figure::Cloud => Shape::Polygon {
            vertices,
            cloud: true,
        },
        Figure::Path => Shape::PolyLine {
            vertices,
            start: none,
            end: none,
        },
    })
}
