#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    German,
}

const PROMPTS: &[(&str, &str)] = &[
    ("Click to add title", "Titel hinzufügen"),
    ("Click to add subtitle", "Untertitel hinzufügen"),
    ("Click to add text", "Text hinzufügen"),
    ("Click icon to add chart", "Diagramm hinzufügen"),
    ("Click icon to add table", "Tabelle hinzufügen"),
    ("Click icon to add SmartArt graphic", "Schaubild hinzufügen"),
    ("Click icon to add media", "Medien hinzufügen"),
    ("Click icon to add picture", "Bild hinzufügen"),
];

impl Language {
    pub fn of(tag: &str) -> Self {
        if tag.to_ascii_lowercase().starts_with("de") {
            Self::German
        } else {
            Self::English
        }
    }

    pub fn prompt(self, english: &str) -> String {
        let german = PROMPTS.iter().find(|(source, _)| *source == english);
        match (self, german) {
            (Self::German, Some((_, german))) => (*german).to_string(),
            _ if english.contains("SmartArt") => "Click to add diagram".to_string(),
            _ => english
                .strip_prefix("Click icon")
                .map_or_else(|| english.to_string(), |rest| format!("Click{rest}")),
        }
    }
}
