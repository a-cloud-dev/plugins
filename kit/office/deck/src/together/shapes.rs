use std::collections::BTreeMap;

use deckcraft_engine::model::{Shape, ShapeId, ShapeKind, Slide, walk};
use office_bridge::together::Merged;
use office_bridge::together::tree::merge_as_by;

use super::diagrams::merge_diagram;
use super::merge::{order, present};
use super::texts::SPECIAL;

const TOP: u32 = 0;

#[derive(Clone, PartialEq)]
struct Piece {
    up: u32,
    shape: Shape,
}

#[derive(Default)]
struct Pieces {
    all: BTreeMap<u32, Piece>,
    lines: BTreeMap<u32, Vec<u32>>,
}

impl Pieces {
    fn of(shapes: &[Shape]) -> Self {
        let mut out = Self::default();
        out.add(shapes, TOP);
        out
    }

    fn add(&mut self, shapes: &[Shape], up: u32) {
        for shape in shapes {
            let id = shape.id.0;
            let mut own = shape.clone();
            if own.diagram.is_none()
                && let Some(children) = own.children_mut()
            {
                let children = std::mem::take(children);
                self.add(&children, id);
            }
            self.lines.entry(up).or_default().push(id);
            self.all.insert(id, Piece { up, shape: own });
        }
    }
}

fn merge_piece(base: &Piece, theirs: &Piece, mine: &Piece) -> Merged<Piece> {
    let sides = [&base.shape, &theirs.shape, &mine.shape];
    let is_diagram = sides.iter().all(|one| one.diagram.is_some());
    let shape = if is_diagram && theirs.shape != base.shape && mine.shape != base.shape {
        merge_diagram(sides)?
    } else {
        merge_as_by(&base.shape, &theirs.shape, &mine.shape, SPECIAL)?
    };
    let up = if mine.up == base.up {
        theirs.up
    } else {
        mine.up
    };
    Ok(Piece { up, shape })
}

struct Builder {
    all: BTreeMap<u32, Piece>,
    sides: [Pieces; 3],
}

impl Builder {
    fn build(&mut self, up: u32) -> Vec<Shape> {
        let empty = Vec::new();
        let lines = [0, 1, 2].map(|at: usize| self.sides[at].lines.get(&up).unwrap_or(&empty));
        let inside = |id| self.all.get(&id).is_some_and(|piece| piece.up == up);
        let mut line = order(lines.map(Vec::as_slice), inside);
        let known = |id: &u32| line.contains(id);
        let rest = self.all.iter().filter(|(_, piece)| piece.up == up);
        let rest: Vec<u32> = rest.map(|(id, _)| *id).filter(|id| !known(id)).collect();
        line.extend(rest);
        line.into_iter().filter_map(|id| self.one(id)).collect()
    }

    fn one(&mut self, id: u32) -> Option<Shape> {
        let mut shape = self.all.remove(&id)?.shape;
        if shape.diagram.is_none() && shape.is_group() {
            let inside = self.build(id);
            if inside.is_empty() {
                return None;
            }
            if let Some(children) = shape.children_mut() {
                *children = inside;
            }
        }
        Some(shape)
    }
}

pub fn merge_shapes(all: [&[Shape]; 3]) -> Merged<Vec<Shape>> {
    if all[2] == all[0] {
        return Ok(all[1].to_vec());
    }
    if all[1] == all[0] {
        return Ok(all[2].to_vec());
    }
    let sides = all.map(Pieces::of);
    let mut found = BTreeMap::new();
    for id in sides.iter().flat_map(|side| side.all.keys()) {
        if found.contains_key(id) {
            continue;
        }
        let held = [0, 1, 2].map(|at: usize| sides[at].all.get(id));
        if let Some(piece) = present(held, merge_piece)? {
            found.insert(*id, piece);
        }
    }
    let ids: Vec<u32> = found.keys().copied().collect();
    for piece in found.values_mut() {
        if ids.binary_search(&piece.up).is_err() {
            piece.up = TOP;
        }
    }
    let mut builder = Builder { all: found, sides };
    let mut out = builder.build(TOP);
    let left: Vec<u32> = builder.all.keys().copied().collect();
    out.extend(left.into_iter().filter_map(|id| builder.one(id)));
    Ok(out)
}

fn untied(shapes: &mut [Shape], known: &[ShapeId]) {
    for shape in shapes {
        if let ShapeKind::Connector { start, end } = &mut shape.kind {
            for tie in [start, end] {
                *tie = tie.filter(|(id, _)| known.contains(id));
            }
        }
        if let ShapeKind::Table(table) = &mut shape.kind {
            let widest = table.rows.iter().map(|row| row.cells.len()).max();
            let wide = widest.unwrap_or(0).max(table.cols.len());
            let last = table.cols.last().copied().unwrap_or(72.0);
            table.cols.resize(wide, last);
            for row in &mut table.rows {
                row.cells.resize_with(wide, Default::default);
            }
        }
        if let Some(children) = shape.children_mut() {
            untied(children, known);
        }
    }
}

pub fn swept(mut slide: Slide) -> Slide {
    let mut known = Vec::new();
    walk(&slide.shapes, &mut |shape, _| known.push(shape.id));
    untied(&mut slide.shapes, &known);
    slide.animations.retain_mut(|motion| {
        motion.trigger = motion.trigger.filter(|id| known.contains(id));
        known.contains(&motion.shape)
    });
    slide
}
