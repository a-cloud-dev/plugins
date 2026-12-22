use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<String>,
    pub color: Option<String>,
    pub background: Option<String>,
    pub size: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum MailBlockKind {
    Paragraph,
    Heading,
    Item,
    Preformatted,
    Rule,
    Image,
    Table,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum MailAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailLength {
    pub value: u16,
    pub percent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailImage {
    pub local: Option<String>,
    pub remote: Option<String>,
    pub alt: String,
    pub width: Option<u16>,
    pub height: Option<u16>,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailCell {
    pub blocks: Vec<MailBlock>,
    pub header: bool,
    pub colspan: u16,
    pub rowspan: u16,
    pub background: Option<String>,
    pub width: Option<MailLength>,
    pub padding: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailTable {
    pub rows: Vec<Vec<MailCell>>,
    pub layout: bool,
    pub border: bool,
    pub width: Option<MailLength>,
    pub background: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailBlock {
    pub kind: MailBlockKind,
    pub level: u8,
    pub marker: Option<String>,
    pub quote: u8,
    pub align: MailAlign,
    pub spans: Vec<MailSpan>,
    pub image: Option<MailImage>,
    pub table: Option<MailTable>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailBody {
    pub blocks: Vec<MailBlock>,
    pub remote_images: u32,
}

pub fn export_mail_block_types(config: &Config) -> Result<(), ExportError> {
    MailBody::export_all(config)
}
