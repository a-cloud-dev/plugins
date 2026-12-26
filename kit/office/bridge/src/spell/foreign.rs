use spellbook::Dictionary;

const LISTS: [(&str, &str); 5] = [
    ("da", "danish"),
    ("es", "spanish"),
    ("fr", "french"),
    ("nl", "dutch"),
    ("pl", "polish"),
];

pub fn list_of(lang: &str) -> Option<&'static str> {
    let lower = lang.to_ascii_lowercase().replace('_', "-");
    let (main, region) = lower.split_once('-').unwrap_or((&lower, ""));
    match main {
        "de" => Some("german"),
        "pt" if region.is_empty() || region == "br" => Some("brazilian"),
        "pt" => Some("portuguese"),
        _ => LISTS
            .iter()
            .find(|(own, _)| *own == main)
            .map(|(_, list)| *list),
    }
}

pub struct Foreign(Dictionary);

fn straight(word: &str) -> String {
    word.replace('’', "'")
}

impl Foreign {
    pub fn new(data: &[u8]) -> Result<Self, String> {
        let damaged = "the word list is damaged";
        let (length, rest) = data.split_first_chunk::<4>().ok_or(damaged)?;
        let length = usize::try_from(u32::from_le_bytes(*length)).map_err(|e| e.to_string())?;
        let (affixes, words) = rest.split_at_checked(length).ok_or(damaged)?;
        let text = |part| std::str::from_utf8(part).map_err(|error| error.to_string());
        let list = Dictionary::new(text(affixes)?, text(words)?);
        list.map(Self).map_err(|error| error.to_string())
    }

    pub fn right(&self, word: &str) -> bool {
        let word = straight(word);
        self.0.check(&word)
            || (word.contains('-') && word.split('-').all(|part| self.0.check(part)))
    }

    pub fn guesses(&self, word: &str, most: usize) -> Vec<String> {
        let mut found = Vec::new();
        self.0.suggest(&straight(word), &mut found);
        found.truncate(most);
        if word.contains('’') {
            for text in &mut found {
                *text = text.replace('\'', "’");
            }
        }
        found
    }
}
