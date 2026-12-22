use crate::error::{OfficeError, Result};
use crate::limits::Limits;
use crate::model::{KeptContent, OfficeKind, OfficeModel, Summary, summarize};
use crate::package::Package;
use crate::{docx, pptx, xlsx};

#[derive(Clone, Debug)]
pub struct Opened {
    pub model: OfficeModel,
    pub kept: Vec<KeptContent>,
    pub read_only: Option<String>,
    pub has_macros: bool,
}

pub fn open(kind: OfficeKind, bytes: Vec<u8>, limits: &Limits) -> Result<Opened> {
    let mut package = Package::open(bytes, *limits)?;
    let has_macros = package
        .names()
        .iter()
        .any(|name| name.contains("vbaProject"))
        || package
            .read_text("[Content_Types].xml")
            .is_ok_and(|types| types.contains("macroEnabled"));
    let opened = match kind {
        OfficeKind::Document => docx::open(&mut package, limits),
        OfficeKind::Spreadsheet => xlsx::open(&mut package, limits),
        OfficeKind::Presentation => pptx::open(&mut package, limits),
        OfficeKind::Pdf => Err(OfficeError::Model(
            "a PDF is edited in the browser editor".into(),
        )),
    }?;
    Ok(Opened {
        has_macros,
        ..opened
    })
}

pub fn save(
    kind: OfficeKind,
    original: Vec<u8>,
    model: &OfficeModel,
    limits: &Limits,
) -> Result<Vec<u8>> {
    let mut package = Package::open(original, *limits)?;
    match (kind, model) {
        (OfficeKind::Document, OfficeModel::Document(model)) => {
            docx::save(&mut package, model, limits)?
        }
        _ => {
            return Err(OfficeError::Model(
                "the model does not fit the file kind".into(),
            ));
        }
    }
    package.write()
}

pub fn blank(kind: OfficeKind) -> Result<Vec<u8>> {
    match kind {
        OfficeKind::Document => docx::blank(),
        OfficeKind::Spreadsheet => xlsx::blank(),
        OfficeKind::Presentation => pptx::blank(),
        OfficeKind::Pdf => Err(OfficeError::Model("a blank PDF cannot be created".into())),
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenMeta {
    pub kept: Vec<KeptContent>,
    pub read_only: Option<String>,
    pub has_macros: bool,
    pub summary: Summary,
    pub model_bytes: u64,
}

pub fn frame_open(opened: Opened) -> Result<Vec<u8>> {
    let model =
        serde_json::to_vec(&opened.model).map_err(|error| OfficeError::Model(error.to_string()))?;
    let meta = OpenMeta {
        summary: summarize(&opened.model),
        kept: opened.kept,
        read_only: opened.read_only,
        has_macros: opened.has_macros,
        model_bytes: model.len() as u64,
    };
    let mut out =
        serde_json::to_vec(&meta).map_err(|error| OfficeError::Model(error.to_string()))?;
    out.push(b'\n');
    out.extend_from_slice(&model);
    Ok(out)
}

pub fn split_open(output: &[u8]) -> Result<(OpenMeta, &[u8])> {
    let end = output
        .iter()
        .position(|b| *b == b'\n')
        .ok_or_else(|| OfficeError::Model("no header line".into()))?;
    let meta = serde_json::from_slice(&output[..end])
        .map_err(|error| OfficeError::Model(error.to_string()))?;
    Ok((meta, &output[end + 1..]))
}

pub fn frame_saved(file: &[u8], opened: Option<&[u8]>) -> Vec<u8> {
    let opened = opened.unwrap_or_default();
    let mut out = Vec::with_capacity(8 + file.len() + opened.len());
    out.extend_from_slice(&(file.len() as u64).to_be_bytes());
    out.extend_from_slice(file);
    out.extend_from_slice(opened);
    out
}

pub fn split_saved(output: &[u8]) -> Result<(&[u8], Option<&[u8]>)> {
    let (head, body) = output
        .split_at_checked(8)
        .ok_or_else(|| OfficeError::Model("no saved header".into()))?;
    let length = u64::from_be_bytes(
        head.try_into()
            .map_err(|_| OfficeError::Model("saved header".into()))?,
    ) as usize;
    let (file, opened) = body
        .split_at_checked(length)
        .ok_or_else(|| OfficeError::Model("short saved output".into()))?;
    Ok((file, Some(opened).filter(|opened| !opened.is_empty())))
}
