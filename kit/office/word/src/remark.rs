use serde_json::{Value, json};
use wordcraft_engine::Selection;
use wordcraft_engine::doc::{Document, Pos};

use crate::Editor;
use crate::together::found_place;

pub const HOLD: &str = "surface.hold";
pub const HELD: &str = "surface.held";
pub const REMARK: &str = "surface.remark";

const GONE: &str = "what is commented on is gone";

pub struct Kept {
    document: Document,
    from: Pos,
    to: Pos,
}

impl Kept {
    fn of(document: &Document, selection: &Selection) -> Self {
        let (from, to) = selection.ordered();
        let (from, to) = if from == to {
            word_at(document, from)
        } else {
            (from, to)
        };
        Self {
            document: document.clone(),
            from,
            to,
        }
    }

    fn followed(&self, document: &Document) -> Option<Self> {
        let from = led(&self.document, document, &self.from)?;
        let to = led(&self.document, document, &self.to)?;
        let is_gone = from == to && self.from != self.to;
        (!is_gone).then(|| Self {
            document: document.clone(),
            from,
            to,
        })
    }
}

fn cell_of(place: &Pos) -> &[u32] {
    let path = &place.path.0;
    &path[..path.len().saturating_sub(1)]
}

fn led(old: &Document, new: &Document, place: &Pos) -> Option<Pos> {
    let found = found_place([old, new, old], new, place)?;
    let back = found_place([new, old, new], old, &found)?;
    (cell_of(&back) == cell_of(place)).then_some(found)
}

fn word_at(document: &Document, at: Pos) -> (Pos, Pos) {
    let Some(paragraph) = document.para_at(&at) else {
        return (at.clone(), at);
    };
    let (from, to) = paragraph.word_at(at.off);
    let word = paragraph.text.get(from..to).unwrap_or_default();
    let to = from + word.trim_end().len();
    (
        Pos {
            off: from,
            ..at.clone()
        },
        Pos { off: to, ..at },
    )
}

impl Editor {
    pub(crate) fn hold(&mut self) -> Value {
        self.remark = Some(Kept::of(&self.session.doc, &self.session.sel));
        json!({ "value": self.held()["value"].take(), "requests": [] })
    }

    pub(crate) fn held(&mut self) -> Value {
        let Some(kept) = &self.remark else {
            return json!({ "value": null });
        };
        let Some(kept) = kept.followed(&self.session.doc) else {
            return json!({ "value": { "gone": true, "marks": [] } });
        };
        let layout = self.laid();
        let hint = self.session.page_hint;
        let marks: Vec<Value> = layout
            .selection_rects(&self.session.doc, &kept.from, &kept.to, hint)
            .into_iter()
            .map(|(page, area)| json!([page, area.x, area.y, area.w, area.h]))
            .collect();
        self.remark = Some(kept);
        json!({ "value": { "gone": false, "marks": marks } })
    }

    pub(crate) fn remark(&mut self, params: &Value) -> Result<Value, String> {
        let document = &self.session.doc;
        let kept = self
            .remark
            .as_ref()
            .and_then(|kept| kept.followed(document));
        let kept = kept.ok_or(GONE)?;
        let place = Selection {
            anchor: kept.from,
            focus: kept.to,
        };
        let before = std::mem::replace(&mut self.session.sel, place);
        let given = json!({ "text": params["text"] });
        let answer = self.run_alone("review.newComment", &given);
        if answer.is_err() {
            self.session.sel = before;
            return answer;
        }
        self.remark = None;
        self.run_alone("caret.left", &json!({}))?;
        answer
    }
}
