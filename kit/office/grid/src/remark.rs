use std::sync::Arc;

use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{Comment, Sheet, Workbook};
use serde_json::{Value as Json, json};

use crate::Editor;
use crate::together::{Axis, followed};
use crate::window::frame;

pub(crate) const HOLD: &str = "surface.hold";
pub(crate) const HELD: &str = "surface.held";
pub(crate) const REMARK: &str = "surface.remark";

const GONE: &str = "what is commented on is gone";
const CHANGED: &str = "the text has changed";
const PROTECTED: &str = "The sheet is protected";

#[derive(Clone, PartialEq)]
struct Seen {
    threaded: bool,
    text: String,
}

pub(crate) struct Kept {
    book: Arc<Workbook>,
    sheet: u64,
    at: CellRef,
    is_note: bool,
    is_gone: bool,
    seen: Option<Seen>,
}

fn seen(comment: Option<&Comment>) -> Option<Seen> {
    comment.map(|comment| Seen {
        threaded: comment.threaded,
        text: comment.text.clone(),
    })
}

impl Kept {
    fn is_changed(&self, now: &Option<Seen>) -> bool {
        match self.is_note {
            true => *now != self.seen,
            false => now.as_ref().is_some_and(|seen| !seen.threaded),
        }
    }

    fn found<'a>(&self, book: &'a Workbook) -> Option<(usize, &'a Sheet)> {
        let mut sheets = book.sheets.iter().enumerate();
        let (at, sheet) = sheets.find(|(_, sheet)| sheet.uid.get() == self.sheet)?;
        (!self.is_gone).then_some((at, sheet))
    }

    fn follow(&mut self, book: &Arc<Workbook>) {
        if Arc::ptr_eq(&self.book, book) {
            return;
        }
        let was = std::mem::replace(&mut self.book, book.clone());
        let Some((at, _)) = self.found(&was) else {
            return;
        };
        let Some(lines) = followed(&was, book, at) else {
            return;
        };
        let line = match lines.axis {
            Axis::Rows => self.at.row,
            Axis::Cols => self.at.col,
        };
        self.is_gone = lines
            .gone
            .iter()
            .any(|(from, count)| (*from..from + count).contains(&line));
        self.at = lines.follow(self.at);
    }
}

impl Editor {
    pub(crate) fn hold(&mut self, params: &Json) -> Result<Json, String> {
        let document = self.document()?;
        let book = document.wb.clone();
        let before = self.remark.as_ref().filter(|_| params["again"] == true);
        let (at, cell) = match before.and_then(|kept| Some((kept.found(&book)?.0, kept.at))) {
            Some(place) => place,
            None => (document.sheet_index(), document.selection.active),
        };
        let sheet = book.sheet(at).ok_or("there is no sheet")?;
        if sheet.is_protected() {
            return Err(PROTECTED.into());
        }
        let mut found = seen(sheet.comments.get(&cell));
        if let (Some(seen), Some(shown)) = (&mut found, params["shown"].as_str()) {
            seen.text = shown.to_string();
        }
        let wanted = before.map_or(params["note"] == true, |kept| kept.is_note);
        self.remark = Some(Kept {
            sheet: sheet.uid.get(),
            at: cell,
            is_note: found.as_ref().map_or(wanted, |seen| !seen.threaded),
            is_gone: false,
            seen: found,
            book,
        });
        self.held()
    }

    pub(crate) fn held(&self) -> Result<Json, String> {
        let document = self.document()?;
        let Some(kept) = &self.remark else {
            return Ok(Json::Null);
        };
        let Some((at, sheet)) = kept.found(&document.wb) else {
            return Ok(json!({ "gone": true }));
        };
        let comment = sheet.comments.get(&kept.at);
        let is_reply = !kept.is_note && comment.is_some_and(|comment| comment.threaded);
        let is_shown = at == document.sheet_index();
        Ok(json!({
            "gone": false,
            "changed": kept.is_changed(&seen(comment)),
            "sheet": at,
            "cell": kept.at.a1(),
            "frame": is_shown.then(|| frame(sheet, self.paper.as_ref(), kept.at)),
            "kind": if kept.is_note { "note" } else if is_reply { "reply" } else { "comment" },
            "author": comment.map(|comment| &comment.author),
            "text": comment.map(|comment| &comment.text),
        }))
    }

    pub(crate) fn remark(&mut self, params: &Json) -> Result<Json, String> {
        let kept = self.remark.as_ref().ok_or(GONE)?;
        let (sheet, held) = kept.found(&self.document()?.wb).ok_or(GONE)?;
        let now = seen(held.comments.get(&kept.at));
        if kept.is_changed(&now) {
            return Err(CHANGED.into());
        }
        let text = params["text"].as_str().unwrap_or_default().trim();
        let cell = kept.at.a1();
        let place = json!({ "sheet": sheet, "cell": cell });
        let written = |more: Json| {
            let mut all = place.clone();
            all["text"] = json!(text);
            if !more.is_null() {
                all["author"] = more;
            }
            all
        };
        let author = params["author"].clone();
        let (id, given) = match (kept.is_note, &now) {
            (true, None) if text.is_empty() => {
                self.remark = None;
                return Ok(Json::Null);
            }
            (true, None) => ("review.newNote", written(author)),
            (true, Some(_)) if text.is_empty() => (
                "review.deleteComment",
                json!({ "sheet": sheet, "cell": cell, "primaryOnly": true }),
            ),
            (true, Some(_)) => ("review.newNote", written(Json::Null)),
            (false, None) => ("review.newComment", written(author)),
            (false, Some(_)) => ("review.replyComment", written(author)),
        };
        self.apply(id, given)?;
        self.remark = None;
        Ok(Json::Null)
    }

    pub(crate) fn follow_remark(&mut self) {
        let Some(book) = self.session.active().map(|document| &document.wb) else {
            return;
        };
        if let Some(kept) = &mut self.remark {
            kept.follow(book);
        }
    }
}
