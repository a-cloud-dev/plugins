mod cells;
mod free;
mod looks;
mod pack;
mod slides;
#[cfg(test)]
mod tests;
mod words;

use crate::pdf::Trouble;
use pack::Pack;

const MOST_PAGES: usize = 500;
const LONGEST: usize = 20_000;
const MOST_TEXT: usize = 4 * 1024 * 1024;
const LOCKED: &[u8] = b"\xD0\xCF\x11\xE0";

pub fn read(bytes: Vec<u8>) -> Result<Vec<String>, Trouble> {
    if bytes.starts_with(LOCKED) {
        return Err(Trouble::Locked);
    }
    let mut pack = Pack::open(bytes)?;
    let pages = if pack.has("word/document.xml") {
        words::read(&mut pack)?
    } else if pack.has("xl/workbook.xml") {
        cells::read(&mut pack)?
    } else if pack.has("ppt/presentation.xml") {
        slides::read(&mut pack)?
    } else if pack.has("content.xml") {
        free::read(&mut pack)?
    } else {
        return Err(Trouble::Damaged);
    };
    Ok(cut(pages))
}

fn cut(pages: Vec<String>) -> Vec<String> {
    let mut cut = Vec::new();
    for page in pages {
        let mut rest = page.trim_end();
        while rest.len() > LONGEST {
            let most = rest.floor_char_boundary(LONGEST);
            let end = rest[..most].rfind(['\n', ' ']).map_or(most, |at| at + 1);
            cut.push(rest[..end].to_owned());
            rest = &rest[end..];
        }
        cut.push(rest.to_owned());
    }
    cut.truncate(MOST_PAGES);
    while cut.len() > 1 && cut.last().is_some_and(String::is_empty) {
        cut.pop();
    }
    if cut.is_empty() {
        cut.push(String::new());
    }
    cut
}
