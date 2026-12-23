use crate::{
    Line, MergeStrategy, OcrError, OcrImage, RecognizeOptions, Recognizer, StrategyOutcome,
};

pub const LANGUAGES: &[(&str, &str)] = &[("en", "English")];
pub const DETECTION_MODEL: &str = "text-detection.onnx";
pub const RECOGNITION_MODEL: &str = "text-recognition.onnx";
pub const MODEL_PAIRS: [(&str, &str); 2] = [
    (DETECTION_MODEL, RECOGNITION_MODEL),
    ("text-detection.rten", "text-recognition.rten"),
];

#[derive(Clone, Copy, Debug)]
pub enum Models {}

impl Models {
    pub fn find() -> Option<Self> {
        None
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Ocr {}

impl Ocr {
    pub fn from_bytes(_: Vec<u8>, _: Vec<u8>) -> Result<Self, OcrError> {
        Err(OcrError::NoModels)
    }

    pub fn from_installed_bytes(_: &str, _: Vec<u8>, _: Vec<u8>) -> Result<Self, OcrError> {
        Err(OcrError::NoModels)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum OcrsRecognizer {}

impl OcrsRecognizer {
    pub fn from_ocr(engine: Ocr) -> Self {
        match engine {}
    }

    pub fn from_addon(engine: Ocr, _: &[String]) -> Self {
        match engine {}
    }

    pub fn find() -> Result<Self, OcrError> {
        Err(OcrError::NoModels)
    }
}

impl Recognizer for OcrsRecognizer {
    fn id(&self) -> &'static str {
        match *self {}
    }

    fn available(&self) -> bool {
        match *self {}
    }

    fn languages(&self) -> Vec<(String, String)> {
        match *self {}
    }

    fn recognize(&self, _: &OcrImage, _: &RecognizeOptions) -> Result<Vec<Line>, OcrError> {
        match *self {}
    }
}

pub fn recognize_with_strategy(
    _: &dyn Recognizer,
    _: Option<&dyn Recognizer>,
    _: MergeStrategy,
    _: &OcrImage,
    _: &RecognizeOptions,
) -> Result<StrategyOutcome, OcrError> {
    Err(OcrError::NoModels)
}

pub fn lines_from_json(_: &str, _: &str) -> Result<Vec<Line>, OcrError> {
    Err(OcrError::NoModels)
}
