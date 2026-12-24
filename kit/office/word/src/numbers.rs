use std::sync::Arc;

use serde_json::Value;
use wordcraft_engine::doc::props::Align;
use wordcraft_engine::doc::{Block, InlineObject, Paragraph, StoryRef};

use crate::Editor;

const OBJECT: usize = '\u{FFFC}'.len_utf8();

fn at(paragraph: &Paragraph, name: &str) -> Option<usize> {
    let mut objects = paragraph.objects_with_offsets();
    let found = objects.find(|(_, object)| {
        matches!(object, InlineObject::Field { instr, .. }
            if instr.split_whitespace().next() == Some(name))
    });
    found.map(|(place, _)| place)
}

fn total() -> InlineObject {
    InlineObject::Field {
        instr: "NUMPAGES".into(),
        result: "1".into(),
        locked: false,
        dirty: false,
        code: false,
        form: String::new(),
    }
}

fn counted(paragraph: &mut Paragraph, [first, second]: [&str; 2]) -> Option<()> {
    let page = at(paragraph, "PAGE")?;
    let look = paragraph.props_of_char(page).clone();
    let after = page + OBJECT;
    paragraph.insert_text(after, second, &look).ok()?;
    paragraph
        .insert_object(after + second.len(), total(), &look)
        .ok()?;
    if !paragraph.text.get(..page)?.ends_with(first) {
        paragraph.insert_text(page, first, &look).ok()?;
    }
    Some(())
}

fn plain(paragraph: &mut Paragraph, [first, second]: [&str; 2]) -> Option<()> {
    let page = at(paragraph, "PAGE")?;
    let pages = at(paragraph, "NUMPAGES")?;
    let after = page + OBJECT;
    if paragraph.text.get(after..pages)? != second {
        return None;
    }
    paragraph.delete(after, pages + OBJECT).ok()?;
    if paragraph.text.get(..page)?.ends_with(first) {
        paragraph.delete(page - first.len(), page).ok()?;
    }
    Some(())
}

fn wanted(old: &Paragraph, params: &Value, words: [&str; 2]) -> Paragraph {
    let mut new = old.clone();
    let done = match (params["format"].is_string(), at(old, "NUMPAGES")) {
        (true, None) => counted(&mut new, words),
        (false, Some(_)) => plain(&mut new, words),
        _ => Some(()),
    };
    if done.is_none() {
        new = old.clone();
    }
    if !old.text.contains('\t') {
        new.props.align = Some(match params["align"].as_str() {
            Some("left") => Align::Left,
            Some("right") => Align::Right,
            _ => Align::Center,
        });
    }
    new
}

impl Editor {
    pub(crate) fn number_as_asked(
        &mut self,
        answer: &Value,
        params: &Value,
        words: [&str; 2],
        mark: u64,
    ) {
        let part = answer["story"].as_u64().and_then(|id| id.try_into().ok());
        let Some(story) = part.map(StoryRef::Part) else {
            return;
        };
        let blocks = self.session.doc.story(story).into_iter().flatten();
        let mut paragraphs = blocks.enumerate().filter_map(|(index, block)| {
            let paragraph = block.as_para()?;
            at(paragraph, "PAGE").map(|_| (index, paragraph))
        });
        let (Some((index, old)), None) = (paragraphs.next(), paragraphs.next()) else {
            return;
        };
        let new = wanted(old, params, words);
        if new == *old {
            return;
        }
        if self.session.undo_mark() == mark {
            self.session.checkpoint("Page Number");
        }
        if let Ok(blocks) = self.session.doc.story_mut(story)
            && let Some(block) = blocks.get_mut(index)
        {
            *block = Arc::new(Block::Para(new));
        }
        self.session.touch();
    }
}
