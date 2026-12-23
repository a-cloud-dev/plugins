use std::path::{Path, PathBuf};

use crate::{Line, OcrError, OcrImage, RecognizeOptions, Recognizer};

pub const LANGUAGE_CODES: &[(&str, &str)] = &[];

pub fn reads_language(_: &str) -> bool {
    false
}

pub fn path_search() -> Option<PathBuf> {
    None
}

pub fn program_is_usable(_: &Path) -> bool {
    false
}

#[derive(Clone, Copy, Debug)]
pub struct TesseractCli;

impl TesseractCli {
    pub fn new(_: PathBuf) -> Self {
        Self
    }

    pub fn at(_: PathBuf) -> Option<Self> {
        None
    }

    pub fn find() -> Option<Self> {
        None
    }

    pub fn version(&self) -> Option<String> {
        None
    }
}

impl Recognizer for TesseractCli {
    fn id(&self) -> &'static str {
        "tesseract"
    }

    fn available(&self) -> bool {
        false
    }

    fn languages(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    fn recognize(&self, _: &OcrImage, _: &RecognizeOptions) -> Result<Vec<Line>, OcrError> {
        Err(OcrError::NoModels)
    }
}
