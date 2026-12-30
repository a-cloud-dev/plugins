use super::amounts::read;
use super::lines::Line;
use super::money::currency;

const LEAST: usize = 2;

fn is_value(line: &Line<'_>) -> bool {
    let is_alone = (1..=3).contains(&line.tokens.len());
    let letters = |text: &str| text.chars().any(char::is_alphabetic) && currency(text).is_none();
    is_alone
        && line.tokens.iter().all(|token| !letters(token.text))
        && (0..line.tokens.len()).any(|at| read(line, at).is_some())
}

fn is_sign(line: &Line<'_>) -> bool {
    line.tokens.len() == 1 && currency(line.tokens[0].text).is_some()
}

pub fn beside<'l, 'a>(lines: &'l [Line<'a>], at: usize) -> Option<&'l Line<'a>> {
    let rest = &lines[at + 1..];
    let below = rest
        .iter()
        .take_while(|line| !is_value(line) && !is_sign(line))
        .count();
    let start = at
        + 1
        + below
        + rest[below..]
            .iter()
            .take_while(|line| is_sign(line))
            .count();
    let many = lines[start..]
        .iter()
        .take_while(|line| is_value(line))
        .count();
    let above = lines[..at]
        .iter()
        .rev()
        .take_while(|line| !is_value(line))
        .count();
    let is_block = many >= LEAST && above + 1 + below >= many && below < many;
    is_block.then(|| &lines[start + many - 1 - below])
}
