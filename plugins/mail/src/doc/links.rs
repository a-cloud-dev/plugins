const SCHEMES: [&str; 3] = ["https://", "http://", "mailto:"];
const CLOSING: &[char] = &['.', ',', ';', ':', '!', '?', ')', ']', '>', '"', '\'', '*'];

pub enum Piece<'a> {
    Words(&'a str),
    Link { shown: &'a str, to: String },
}

pub fn is_safe(address: &str) -> bool {
    let lower = address.to_ascii_lowercase();
    SCHEMES.iter().any(|scheme| lower.starts_with(scheme))
}

fn is_mail(word: &str) -> bool {
    let Some((name, host)) = word.split_once('@') else {
        return false;
    };
    let is_name = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let is_host = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    !name.is_empty()
        && name.chars().all(is_name)
        && host.contains('.')
        && !host.starts_with('.')
        && host.chars().all(is_host)
}

fn target(word: &str) -> Option<String> {
    if is_safe(word) && word.len() > "https://".len() {
        return Some(word.to_owned());
    }
    if word.starts_with("www.") && word.len() > "www.".len() {
        return Some(format!("https://{word}"));
    }
    is_mail(word).then(|| format!("mailto:{word}"))
}

pub fn pieces(line: &str) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut at = 0;
    for word in line.split_inclusive(|c: char| c.is_whitespace()) {
        let lead = word.len() - word.trim_start_matches(['<', '(', '[', '"', '\'']).len();
        let bare = word[lead..].trim_end().trim_end_matches(CLOSING);
        if let Some(to) = target(bare) {
            let from = at + lead;
            if from > start {
                found.push(Piece::Words(&line[start..from]));
            }
            found.push(Piece::Link { shown: bare, to });
            start = from + bare.len();
        }
        at += word.len();
    }
    if start < line.len() {
        found.push(Piece::Words(&line[start..]));
    }
    found
}
