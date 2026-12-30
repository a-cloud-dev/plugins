use std::collections::BTreeSet;

use super::pack::{Pack, Seen, told, walk};
use crate::pdf::Trouble;

const MOST_EDGE: usize = 64 * 1024;

#[derive(Default)]
struct Page {
    pages: Vec<String>,
    text: String,
    cells: usize,
    hidden: usize,
    is_word: bool,
}

impl Page {
    fn turn(&mut self) {
        if !self.text.trim().is_empty() {
            self.pages.push(std::mem::take(&mut self.text));
        }
    }

    fn end(&mut self, sign: char) {
        while self.text.ends_with([' ', '\t']) {
            self.text.pop();
        }
        self.text.push(sign);
    }

    fn see(&mut self, seen: &Seen<'_>) {
        match seen {
            Seen::Open(b"mc:Fallback", _) => self.hidden += 1,
            Seen::Close(b"mc:Fallback") => self.hidden = self.hidden.saturating_sub(1),
            _ if self.hidden > 0 => {}
            Seen::Open(b"w:t", _) => self.is_word = true,
            Seen::Close(b"w:t") => self.is_word = false,
            Seen::Text(text) if self.is_word => self.text.push_str(text),
            Seen::Open(b"w:tab", _) if !self.text.ends_with('\n') => self.text.push('\t'),
            Seen::Open(b"w:cr", _) => self.end('\n'),
            Seen::Open(b"w:br", tag) => match told(tag, b"w:type").as_deref() {
                Some("page") if self.cells == 0 => self.turn(),
                _ => self.end('\n'),
            },
            Seen::Open(b"w:lastRenderedPageBreak", _) if self.cells == 0 => self.turn(),
            Seen::Open(b"w:tc", _) => self.cells += 1,
            Seen::Close(b"w:p") if self.cells > 0 => self.text.push(' '),
            Seen::Close(b"w:p") => self.end('\n'),
            Seen::Close(b"w:tc") => {
                self.cells = self.cells.saturating_sub(1);
                self.end('\t');
            }
            Seen::Close(b"w:tr") => self.end('\n'),
            _ => {}
        }
    }
}

fn plain(bytes: &[u8]) -> Result<Vec<String>, Trouble> {
    let mut page = Page::default();
    walk(bytes, |seen| page.see(&seen))?;
    page.turn();
    Ok(page.pages)
}

fn edges(pack: &mut Pack, start: &str) -> Result<String, Trouble> {
    let (mut text, mut known) = (String::new(), BTreeSet::new());
    for name in pack.names(start) {
        for page in plain(&pack.part(&name)?)? {
            for line in page.lines().filter(|line| !line.trim().is_empty()) {
                if text.len() + line.len() < MOST_EDGE && known.insert(line.to_owned()) {
                    text.push_str(line);
                    text.push('\n');
                }
            }
        }
    }
    Ok(text)
}

pub fn read(pack: &mut Pack) -> Result<Vec<String>, Trouble> {
    let head = edges(pack, "word/header")?;
    let foot = edges(pack, "word/footer")?;
    let notes = edges(pack, "word/footnotes")?;
    let mut pages = plain(&pack.part("word/document.xml")?)?;
    if pages.is_empty() {
        pages.push(String::new());
    }
    if let Some(first) = pages.first_mut() {
        first.insert_str(0, &head);
    }
    if let Some(last) = pages.last_mut() {
        last.push_str(&notes);
        last.push_str(&foot);
    }
    Ok(pages)
}
