pub struct Tags(Vec<(String, String)>);

impl Tags {
    pub fn read(text: &str) -> Option<Self> {
        let mut all: Vec<(String, String)> = Vec::new();
        for one in text.split(';').filter(|one| !one.trim().is_empty()) {
            let (name, value) = one.split_once('=')?;
            let name = name.trim().to_ascii_lowercase();
            if all.iter().any(|(known, _)| *known == name) {
                return None;
            }
            all.push((name, value.trim().to_owned()));
        }
        Some(Self(all))
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let found = self.0.iter().find(|(known, _)| known == name);
        found.map(|(_, value)| value.as_str())
    }

    pub fn is_first(&self, name: &str) -> bool {
        self.0.first().is_some_and(|(known, _)| known == name)
    }

    pub fn has_word(&self, name: &str, word: &str) -> bool {
        self.get(name).is_some_and(|value| {
            let mut words = value.split(':');
            words.any(|one| one.trim().eq_ignore_ascii_case(word))
        })
    }

    pub fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        let text: String = self.get(name)?.split_whitespace().collect();
        crate::wire::raw_of(&text)
    }
}
