mod absent;
mod confidence;
mod image;
mod layer;
mod words;

pub mod addon_manifest;
pub mod addons;
pub mod languages;
pub mod preprocess;
pub mod tesseract;

pub use absent::{
    DETECTION_MODEL, LANGUAGES, MODEL_PAIRS, Models, Ocr, OcrsRecognizer, RECOGNITION_MODEL,
    lines_from_json, recognize_with_strategy,
};
pub use confidence::{ConfidenceBand, band_for, is_suspect, low_confidence};
pub use image::{MAX_PIXELS, MAX_SIDE, OcrError, OcrImage};
pub use layer::{text_layer, visible_text_layer, visible_text_layer_at};
pub use words::{
    Line, MergeStrategy, PlacedWord, RecognizeOptions, Recognizer, StrategyOutcome, Word,
};
