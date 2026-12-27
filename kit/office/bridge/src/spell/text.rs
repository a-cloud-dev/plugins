use std::ops::Range;

const HELD: [char; 4] = ['\'', '’', '-', '\u{ad}'];

fn address(piece: &str) -> bool {
    let dotted = piece
        .trim_end_matches(|sign: char| !sign.is_alphanumeric())
        .split_once('.')
        .is_some_and(|(before, after)| {
            before.ends_with(char::is_alphanumeric) && after.starts_with(char::is_lowercase)
        });
    dotted
        || piece.contains(['@', '\\', '_'])
        || piece.contains("://")
        || piece.contains(char::is_numeric)
}

fn pieces(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut start = None;
    let ends = text.char_indices().map(Some).chain(std::iter::once(None));
    ends.filter_map(move |sign| {
        let gap = sign.is_none_or(|(_, sign)| {
            sign.is_whitespace() || sign.is_control() || sign == '\u{fffc}'
        });
        let at = sign.map_or(text.len(), |(at, _)| at);
        if gap {
            return start.take().map(|from| from..at);
        }
        start.get_or_insert(at);
        None
    })
}

pub fn words(text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    for piece in pieces(text) {
        let Some(inner) = text.get(piece.clone()).filter(|inner| !address(inner)) else {
            continue;
        };
        for part in inner.split(|sign: char| !sign.is_alphabetic() && !HELD.contains(&sign)) {
            let word = part.trim_matches(HELD);
            if word.chars().count() < 2 {
                continue;
            }
            let start = piece.start + (word.as_ptr() as usize - inner.as_ptr() as usize);
            found.push(start..start + word.len());
        }
    }
    found
}
