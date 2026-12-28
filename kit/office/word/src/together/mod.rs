mod fields;
mod flat;
mod numbers;
mod place;
mod steps;

use std::collections::BTreeMap;
use std::sync::Arc;

use office_bridge::together::tree::merge_as;
use office_bridge::together::{Clash, Merged, Shared};
use serde_json::{Value, json};
use wordcraft_engine::doc::{Block, Document, Part};

use crate::originals;

pub use place::{found_place, moved_place};

pub struct Word;

impl Shared for Word {
    type Doc = Document;
    type Apart = numbers::Numbers;

    fn change(old: &Document, new: &Document) -> Result<Option<Value>, String> {
        let new = &fields::quiet(new, old);
        let body = steps::line(&old.body, &new.body)?;
        let parts = steps::parts(&old.parts, &new.parts)?;
        let fields = fields::differing(old, new)?;
        let media = steps::media(old, new)?;
        let originals = originals::step(old, new);
        let nothing = body.is_empty() && parts.is_empty() && fields.is_empty();
        if nothing && media.is_none() && originals.is_none() {
            return Ok(None);
        }
        Ok(Some(
            json!({ "body": body, "parts": parts, "fields": fields, "media": media, "originals": originals }),
        ))
    }

    fn changed(old: &Document, step: &Value) -> Result<Document, String> {
        let mut out = old.clone();
        steps::change_line(&mut out.body, &step["body"])?;
        steps::change_parts(&mut out.parts, &step["parts"])?;
        fields::apply(
            &mut out,
            step["fields"].as_object().ok_or("the fields are missing")?,
        )?;
        steps::add_media(&mut out, &step["media"])?;
        originals::stepped(&mut out, &step["originals"])?;
        Ok(out)
    }

    fn merge(base: &Document, theirs: &Document, mine: &Document) -> Merged<Document> {
        let mut out = mine.clone();
        fields::merge(&mut out, [base, theirs, mine])?;
        out.body = flat::merge_blocks(&base.body, &theirs.body, &mine.body)?;
        out.parts = merge_parts(&base.parts, &theirs.parts, &mine.parts)?;
        originals::joined(&mut out, theirs);
        for (name, bytes) in &theirs.media {
            let held = out
                .media
                .entry(name.clone())
                .or_insert_with(|| bytes.clone());
            if !Arc::ptr_eq(held, bytes) && held != bytes {
                return Err(Clash(name.clone()));
            }
        }
        Ok(out)
    }

    fn apart(base: &Document, theirs: &Document, mine: &Document) -> Option<numbers::Numbers> {
        numbers::Numbers::of(base, theirs, mine)
    }

    fn moved(apart: &numbers::Numbers, document: &Document) -> Result<Document, String> {
        apart.moved(document)
    }

    fn mark(document: &Document) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut mark = DefaultHasher::new();
        for block in &document.body {
            match &**block {
                Block::Para(paragraph) => paragraph.text.hash(&mut mark),
                Block::Table(table) => table.rows.len().hash(&mut mark),
            }
        }
        for (id, part) in &document.parts {
            (id, part.kind as u8, part.blocks.len()).hash(&mut mark);
        }
        for (id, comment) in &document.comments {
            (id, comment.part, comment.parent).hash(&mut mark);
        }
        for num in &document.numbering.nums {
            (num.id, num.abstract_id).hash(&mut mark);
        }
        mark.finish()
    }
}

type Parts = BTreeMap<u32, Part>;

fn merge_parts(base: &Parts, theirs: &Parts, mine: &Parts) -> Merged<Parts> {
    let mut out = Parts::new();
    for id in theirs.keys().chain(mine.keys()) {
        if out.contains_key(id) {
            continue;
        }
        let part = match (base.get(id), theirs.get(id), mine.get(id)) {
            (Some(base), Some(theirs), Some(mine)) => Some(Part {
                kind: mine.kind,
                blocks: flat::merge_blocks(&base.blocks, &theirs.blocks, &mine.blocks)?,
                body: merge_as(&base.body, &theirs.body, &mine.body)?,
            }),
            (None, Some(theirs), Some(mine)) if theirs != mine => {
                return Err(Clash(id.to_string()));
            }
            (None, one, other) => one.or(other).cloned(),
            (Some(base), one, other) => one.or(other).filter(|part| *part != base).cloned(),
        };
        out.extend(part.map(|part| (*id, part)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordcraft_engine::Session;
    use wordcraft_engine::io::{ExportOptions, open_bytes_with, save_bytes_with};

    const REPORT: &[u8] = include_bytes!("../../../../../plugins/office/templates/report-en.docx");

    fn read_again(document: &Document) -> Result<Document, String> {
        let bytes = save_bytes_with("a.docx", document, None, &ExportOptions::default())?;
        Ok(open_bytes_with("a.docx", &bytes, None)?.0)
    }

    #[test]
    fn who_reads_the_same_file_holds_the_same_document() -> Result<(), String> {
        let mut session = Session::new(open_bytes_with("a.docx", REPORT, None)?.0);
        let once = read_again(&session.doc)?;
        assert_eq!(Word::change(&session.doc, &once)?, None);
        for (id, params) in [
            ("caret.docEnd", json!({})),
            ("insert.table", json!({ "rows": 2, "cols": 2 })),
            ("text.insert", json!({ "text": "cell" })),
            ("select.text", json!({ "text": "Results" })),
            ("format.bold", json!({})),
            ("review.newComment", json!({ "text": "Which month?" })),
            ("references.footnote", json!({})),
            ("text.insert", json!({ "text": "a note" })),
        ] {
            let ran = session.run(id, &params).map_err(|error| error.to_string());
            assert!(ran.is_ok(), "{id} {ran:?}");
            let again = read_again(&session.doc)?;
            assert_eq!(Word::change(&again, &read_again(&again)?)?, None, "{id}");
        }
        Ok(())
    }
}
