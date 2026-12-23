use std::path::{Path, PathBuf};

use crate::OcrError;
use crate::addon_manifest::OcrModelManifest;

pub const ADDONS_FOLDER: &str = "ocr-addons";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrModel {
    pub name: String,
    pub engine: String,
    pub folder: PathBuf,
    pub root: PathBuf,
    pub manifest: Option<OcrModelManifest>,
}

impl OcrModel {
    pub fn label(&self) -> Option<&str> {
        self.manifest.as_ref()?.label.as_deref()
    }

    pub fn languages(&self) -> &[String] {
        self.manifest.as_ref().map_or(&[], |held| &held.languages)
    }

    pub fn has_files(&self, _: &[&str]) -> bool {
        false
    }

    pub fn verify(&self) -> Result<usize, OcrError> {
        Err(OcrError::NoModels)
    }

    pub fn read_file(&self, _: &str, _: u64) -> Result<Vec<u8>, OcrError> {
        Err(OcrError::NoModels)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OcrModelDiscovery {
    pub models: Vec<OcrModel>,
    pub notes: Vec<String>,
    pub outside: usize,
}

impl OcrModelDiscovery {
    pub fn by_name(&self, name: &str) -> Option<&OcrModel> {
        self.models.iter().find(|model| model.name == name)
    }
}

pub fn default_roots() -> Vec<PathBuf> {
    Vec::new()
}

pub fn discover_ocr_models_within(
    _: &[PathBuf],
    _: impl FnMut(&Path) -> bool,
) -> OcrModelDiscovery {
    OcrModelDiscovery::default()
}
