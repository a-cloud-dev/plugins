use crate::{OcrError, OcrImage};

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub rect: [f32; 4],
    pub confidence: Option<f32>,
    pub source: String,
}

impl Word {
    pub fn new(text: impl Into<String>, rect: [f32; 4], source: &str) -> Self {
        Self {
            text: text.into(),
            rect,
            confidence: None,
            source: source.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Line {
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognizeOptions {
    pub language: String,
}

impl Default for RecognizeOptions {
    fn default() -> Self {
        Self {
            language: "en".into(),
        }
    }
}

pub trait Recognizer: Send + Sync {
    fn id(&self) -> &'static str;
    fn available(&self) -> bool;
    fn languages(&self) -> Vec<(String, String)>;
    fn recognize(
        &self,
        image: &OcrImage,
        options: &RecognizeOptions,
    ) -> Result<Vec<Line>, OcrError>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MergeStrategy {
    #[default]
    PrimaryOnly,
    ConfidenceWeighted,
    RoverVote,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct StrategyOutcome {
    pub lines: Vec<Line>,
    pub secondary_ran: bool,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedWord {
    pub text: String,
    pub origin: [f64; 2],
    pub across: [f64; 2],
    pub up: [f64; 2],
    pub confidence: Option<f32>,
    pub source: String,
}

impl PlacedWord {
    pub fn place(word: &Word, to_user: impl Fn(f32, f32) -> [f64; 2]) -> Self {
        let [left, top, right, bottom] = word.rect;
        let origin = to_user(left, bottom);
        let along = to_user(right, bottom);
        let above = to_user(left, top);
        Self {
            text: word.text.clone(),
            origin,
            across: [along[0] - origin[0], along[1] - origin[1]],
            up: [above[0] - origin[0], above[1] - origin[1]],
            confidence: word.confidence,
            source: word.source.clone(),
        }
    }
}
