pub const MAX_LANGUAGES: usize = 8;

const MAX_CODE: usize = 16;

pub const SEPARATOR: char = '+';

#[must_use]
pub fn is_set(language: &str) -> bool {
    language.contains(SEPARATOR)
}

pub fn parse_set(language: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for part in language.split(SEPARATOR) {
        let code = part.trim().to_ascii_lowercase();
        let well_formed = !code.is_empty()
            && code.len() <= MAX_CODE
            && code
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !well_formed {
            let shown: String = part.chars().take(MAX_CODE).collect();
            return Err(format!(
                "language code {shown:?}: expected codes joined by '+', e.g. en or en+fr"
            ));
        }
        if out.contains(&code) {
            continue;
        }
        if out.len() >= MAX_LANGUAGES {
            return Err(format!(
                "at most {MAX_LANGUAGES} languages can be read at once"
            ));
        }
        out.push(code);
    }
    Ok(out)
}
