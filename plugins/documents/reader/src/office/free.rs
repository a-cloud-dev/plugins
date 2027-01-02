use super::pack::{Pack, Seen, told, walk};
use crate::pdf::Trouble;

const MOST_SPACES: usize = 40;

#[derive(Default)]
struct Page {
    pages: Vec<String>,
    text: String,
    cells: usize,
    lines: usize,
    hidden: usize,
}

impl Page {
    fn turn(&mut self) {
        if !self.text.trim().is_empty() {
            self.pages.push(std::mem::take(&mut self.text));
        }
    }

    fn see(&mut self, seen: &Seen<'_>) {
        match seen {
            Seen::Open(b"text:tracked-changes", _) => self.hidden += 1,
            Seen::Close(b"text:tracked-changes") => self.hidden = self.hidden.saturating_sub(1),
            _ if self.hidden > 0 => {}
            Seen::Open(b"text:p" | b"text:h", _) => self.lines += 1,
            Seen::Close(b"text:p" | b"text:h") => {
                self.lines = self.lines.saturating_sub(1);
                self.text.push(if self.cells > 0 { ' ' } else { '\n' });
            }
            Seen::Text(text) if self.lines > 0 => self.text.push_str(text),
            Seen::Open(b"text:tab", _) => self.text.push('\t'),
            Seen::Open(b"text:line-break", _) => self.text.push('\n'),
            Seen::Open(b"text:s", tag) => {
                let many = told(tag, b"text:c").and_then(|many| many.parse().ok());
                let many = many.unwrap_or(1).min(MOST_SPACES);
                self.text.extend(std::iter::repeat_n(' ', many));
            }
            Seen::Open(b"text:soft-page-break", _) if self.cells == 0 => self.turn(),
            Seen::Open(b"table:table-cell", _) => self.cells += 1,
            Seen::Close(b"table:table-cell") => {
                self.cells = self.cells.saturating_sub(1);
                self.text.truncate(self.text.trim_end_matches(' ').len());
                self.text.push('\t');
            }
            Seen::Close(b"table:table-row") => {
                self.text.truncate(self.text.trim_end().len());
                self.text.push('\n');
            }
            Seen::Close(b"draw:page") => self.turn(),
            _ => {}
        }
    }
}

fn plain(bytes: &[u8], is_sheet: bool) -> Result<Vec<String>, Trouble> {
    let mut page = Page::default();
    walk(bytes, |seen| {
        page.see(&seen);
        if is_sheet && matches!(seen, Seen::Close(b"table:table")) {
            page.turn();
        }
    })?;
    page.turn();
    Ok(page.pages)
}

pub fn read(pack: &mut Pack) -> Result<Vec<String>, Trouble> {
    let kind = pack.maybe("mimetype")?;
    let is_text = !kind.ends_with(b"spreadsheet") && !kind.ends_with(b"presentation");
    let mut pages = plain(&pack.part("content.xml")?, kind.ends_with(b"spreadsheet"))?;
    if is_text {
        let edges = plain(&pack.maybe("styles.xml")?, false)?.concat();
        match pages.first_mut() {
            Some(first) => first.insert_str(0, &edges),
            None => pages.push(edges),
        }
    }
    Ok(pages)
}
