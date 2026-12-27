use crate::{OcrError, OcrImage};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreprocessOptions {
    pub auto_rotate: bool,
    pub deskew: bool,
    pub denoise: bool,
    pub binarize: bool,
}

#[derive(Debug)]
pub struct Preprocessed {
    pub image: OcrImage,
    pub inverse_transform: InverseTransform,
    pub dpi: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InverseTransform;

impl InverseTransform {
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (x, y)
    }
}

pub fn preprocess(
    image: OcrImage,
    dpi: f32,
    _: &PreprocessOptions,
) -> Result<Preprocessed, OcrError> {
    Ok(Preprocessed {
        image,
        inverse_transform: InverseTransform,
        dpi,
    })
}
