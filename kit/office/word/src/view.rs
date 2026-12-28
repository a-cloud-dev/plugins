use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_engine::cmd::chart::selected_chart;
use wordcraft_engine::cmd::objects::{picked_objects, selected_or_text_box};
use wordcraft_engine::cmd::table_mouse::{cell_rects, selection_rects};
use wordcraft_engine::doc::{PartKind, StoryRef};
use wordcraft_engine::layout::{DocLayout, Placed};
use wordcraft_geom::Point;

use crate::Editor;
use crate::changed::{Band, Changed};

fn bands(changed: Changed) -> Value {
    match changed {
        Changed::Everything => json!(null),
        Changed::Bands(bands) => bands
            .into_iter()
            .map(|Band { page, top, bottom }| json!([page, top, bottom]))
            .collect(),
    }
}

fn held(session: &Session) -> Value {
    let Some((_, mut object)) = selected_or_text_box(session) else {
        return Value::Null;
    };
    let size = object
        .frame()
        .map_or([0.0, 0.0], |(width, height, _)| [width, height]);
    let decorative = object.float_mut().is_some_and(|float| float.alt.decorative);
    json!({
        "size": size,
        "alt": object.alt_text(),
        "decorative": decorative,
        "chart": selected_chart(session).as_deref(),
    })
}

fn also(session: &Session, layout: &DocLayout) -> Vec<Value> {
    let others = picked_objects(session).into_iter().skip(1);
    others
        .filter_map(|at| layout.object(&at, session.page_hint))
        .map(|hit| {
            let area = hit.bounds();
            json!([hit.page, area.x, area.y, area.w, area.h])
        })
        .collect()
}

impl Editor {
    pub fn view(&mut self) -> Value {
        let (layout, changed) = self.refresh();
        let session = &self.session;
        let selection = &session.sel;
        let hint = session.page_hint;
        let pages: Vec<Value> = layout
            .pages
            .iter()
            .map(|page| json!([page.w, page.h]))
            .collect();
        let caret = layout
            .caret_on(&selection.focus, hint)
            .map(|caret| json!([caret.page, caret.x, caret.top, caret.height]));
        let (first, last) = selection.ordered();
        let chosen = match session.cell_range() {
            Some(cells) => cell_rects(&layout, &session.doc, cells),
            None if selection.is_collapsed() => Vec::new(),
            None => selection_rects(&layout, &session.doc, &first, &last, hint),
        };
        let marked: Vec<Value> = chosen
            .into_iter()
            .map(|(page, area)| json!([page, area.x, area.y, area.w, area.h]))
            .collect();
        let object = layout.object(&selection.anchor, hint).filter(|_| {
            selection.anchor.path == selection.focus.path
                && selection.focus.off.abs_diff(selection.anchor.off) == '\u{fffc}'.len_utf8()
        });
        json!({
            "revision": session.rev(),
            "changed": bands(changed),
            "pages": pages,
            "flows": self.flows(),
            "caret": caret,
            "marked": marked,
            "object": object.map(|hit| {
                let frame = hit.bounds();
                json!({ "page": hit.page, "x": frame.x, "y": frame.y, "w": frame.w, "h": frame.h, "size": [hit.rect.w, hit.rect.h], "text": hit.text_box })
            }),
            "also": also(session, &layout),
            "held": held(session),
            "empty": selection.is_collapsed(),
            "story": self.story_name(),
            "undo": session.undo_label(),
            "redo": session.redo_label(),
            "dirty": session.dirty,
        })
    }

    fn story_name(&self) -> &'static str {
        let StoryRef::Part(id) = self.session.story() else {
            return "body";
        };
        match self.session.doc.parts.get(&id).map(|part| part.kind) {
            Some(PartKind::Header | PartKind::Footer) => "header",
            Some(PartKind::Footnote | PartKind::Endnote) => "note",
            _ => "box",
        }
    }

    fn row_height(&self) -> Option<f32> {
        let focus = &self.session.sel.focus;
        let caret = self.shown.caret_on(focus, self.session.page_hint)?;
        let at = Point::new(caret.x, caret.top + caret.height / 2.0);
        let page = self.shown.pages.get(caret.page)?;
        page.items.iter().rev().find_map(|item| match item {
            Placed::Cell { rect, .. } if rect.contains(at) => Some(rect.h),
            _ => None,
        })
    }

    pub fn status(&self) -> Value {
        let document = &self.session.doc;
        let paragraph = document.para_at(&self.session.sel.focus);
        json!({
            "marks": self.session.view.marks,
            "tracking": document.settings.track_changes,
            "paragraph": paragraph.map(|paragraph| {
                let shown = document.styles.resolve_para(&paragraph.props);
                json!({
                    "align": shown.align,
                    "left": shown.indent_left,
                    "right": shown.indent_right,
                    "first": shown.indent_first,
                    "before": shown.space_before,
                    "after": shown.space_after,
                    "lineSpacing": shown.line_spacing,
                    "keepNext": shown.keep_next,
                    "keepLines": shown.keep_lines,
                    "pageBreakBefore": shown.page_break_before,
                    "widowControl": shown.widow_control,
                    "outline": shown.outline_level,
                    "numbering": shown.numbering,
                    "tabs": shown.tabs,
                })
            }),
            "rowHeight": self.row_height(),
            "link": self.link(),
            "mail": self.mail(),
            "protection": document.settings.protection,
            "cover": self.has_cover(),
            "accent": self.accent().hex(),
            "inkHidden": self.session.view.hide_ink,
        })
    }

    fn mail(&self) -> Value {
        let merge = &self.session.merge;
        if merge.headers.is_empty() && merge.kind.is_empty() {
            return Value::Null;
        }
        json!({
            "kind": merge.kind,
            "fields": merge.headers,
            "records": merge.rows.len(),
            "of": merge.source.len(),
            "record": merge.record + 1,
            "preview": merge.preview,
            "highlight": merge.highlight,
        })
    }

    pub fn words(&self) -> Value {
        json!({
            "words": self.session.word_count(),
            "selected": self.session.selected_text().split_whitespace().count(),
        })
    }
}
