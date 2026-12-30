use super::pack::{Pack, Seen, walk};
use crate::pdf::Trouble;

fn plain(bytes: &[u8]) -> Result<String, Trouble> {
    let (mut text, mut cells, mut is_word) = (String::new(), 0_usize, false);
    walk(bytes, |seen| match seen {
        Seen::Open(b"a:t", _) => is_word = true,
        Seen::Close(b"a:t") => is_word = false,
        Seen::Text(part) if is_word => text.push_str(part),
        Seen::Open(b"a:br", _) => text.push('\n'),
        Seen::Open(b"a:tc", _) => cells += 1,
        Seen::Close(b"a:tc") => {
            cells = cells.saturating_sub(1);
            text.truncate(text.trim_end_matches(' ').len());
            text.push('\t');
        }
        Seen::Close(b"a:tr") => text.push('\n'),
        Seen::Close(b"a:p") => text.push(if cells > 0 { ' ' } else { '\n' }),
        _ => {}
    })?;
    Ok(text)
}

pub fn read(pack: &mut Pack) -> Result<Vec<String>, Trouble> {
    let names = pack.names("ppt/slides/slide");
    names.iter().map(|name| plain(&pack.part(name)?)).collect()
}
