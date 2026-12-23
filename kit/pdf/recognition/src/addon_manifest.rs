#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrModelManifest {
    pub name: String,
    pub engine: String,
    pub label: Option<String>,
    pub languages: Vec<String>,
    pub version: Option<String>,
    pub licence: Option<String>,
    pub files: Vec<FileDigest>,
    pub unknown_keys: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDigest {
    pub file: String,
    pub sha256: [u8; 32],
}
