use deckcraft_engine::cmd::table::table_frame;
use deckcraft_engine::cmd::text::{caret_line, text_frame};
use deckcraft_engine::geom::{Affine, Point, Rect};
use deckcraft_engine::{DocState, TextSel};
use deckcraft_text::Pos;
use serde_json::{Value, json};

use crate::Editor;
use crate::outline::slides;
use crate::scene::{chosen, drawing, spot, spots};

pub fn corners(area: Rect, turn: Affine) -> Value {
    let points = [
        Point::new(area.x0, area.y0),
        Point::new(area.x1, area.y0),
        Point::new(area.x1, area.y1),
        Point::new(area.x0, area.y1),
    ];
    spots(&points.map(|point| turn * point))
}

fn areas(state: &DocState, text: &TextSel) -> Option<(Vec<Rect>, Affine)> {
    let (layout, turn) = text_frame(state, text).filter(|_| text.is_range())?;
    let ((from, start), (to, end)) = text.ordered();
    let first = Pos {
        para: from,
        ch: start,
    };
    let last = Pos { para: to, ch: end };
    Some((layout.selection_rects(first, last), turn))
}

pub fn marked(state: &DocState, text: &TextSel) -> Vec<Value> {
    let (areas, turn) = areas(state, text).unwrap_or_default();
    let areas = areas.into_iter();
    areas.map(|area| corners(area, turn)).collect()
}

pub fn covers(state: &DocState, text: &TextSel, at: Point) -> bool {
    areas(state, text).is_some_and(|(areas, turn)| {
        let at = turn.inverse() * at;
        areas.iter().any(|area| area.contains(at))
    })
}

fn cells(state: &DocState) -> Vec<Value> {
    let Some((id, from, to)) = state.selection.cells else {
        return Vec::new();
    };
    let Some(frame) = state.shape(id).and_then(|shape| table_frame(state, shape)) else {
        return Vec::new();
    };
    let rows = from.0.min(to.0)..=from.0.max(to.0);
    rows.flat_map(|row| {
        let columns = from.1.min(to.1)..=from.1.max(to.1);
        columns.map(move |column| (row, column))
    })
    .filter_map(|(row, column)| frame.cell_rect(row, column))
    .map(|area| corners(area, frame.affine))
    .collect()
}

fn typing(state: &DocState) -> Value {
    let Some(text) = &state.selection.text else {
        return Value::Null;
    };
    let caret = caret_line(state, text).map(|(top, bottom)| json!([spot(top), spot(bottom)]));
    json!({
        "shape": text.shape,
        "caret": caret,
        "empty": !text.is_range(),
        "marked": marked(state, text),
        "cell": text.cell,
        "notes": text.notes,
        "composing": state.composition.is_some(),
    })
}

fn remarks(state: &DocState) -> Value {
    state
        .doc
        .slides
        .get(state.selection.slide)
        .map(|slide| {
            slide
                .comments
                .iter()
                .map(|comment| json!([comment.x, comment.y, comment.resolved]))
                .collect()
        })
        .unwrap_or_default()
}

impl Editor {
    pub fn view(&mut self) -> Value {
        let edits = self.count_edits();
        let Some(state) = self.session.active() else {
            return Value::Null;
        };
        let stamps = self.stamps.of(&state.doc);
        let selection = &state.selection;
        let history = &state.history;
        let document = &state.doc;
        json!({
            "revision": state.revision,
            "edits": edits,
            "size": [document.slide_size.width, document.slide_size.height],
            "target": selection.target,
            "slide": selection.slide,
            "picked": selection.slides,
            "slides": slides(document, &stamps),
            "shapes": chosen(&self.session, state),
            "text": typing(state),
            "cells": cells(state),
            "comments": remarks(state),
            "guides": document.guides.iter().map(|guide| json!([guide.vertical, guide.pos])).collect::<Vec<_>>(),
            "drawing": drawing(&self.session),
            "first": document.first_slide_number,
            "undo": history.undo.last().map(|entry| entry.label.clone()),
            "redo": history.redo.last().map(|entry| entry.label.clone()),
            "dirty": state.is_dirty(),
        })
    }
}
