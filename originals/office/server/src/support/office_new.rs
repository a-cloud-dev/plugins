use acloud_core::files::{Condition, Entry, Put};
use acloud_core::{Cloud, Error};
use acloud_office::OfficeKind;
use bytes::Bytes;

use crate::http::Result;
use crate::support::names;

const MAX_ATTEMPTS: u32 = 500;

pub fn with_extension(name: &str, kind: OfficeKind) -> String {
    let extension = kind.extension();
    let suffix = format!(".{extension}");
    if name.to_ascii_lowercase().ends_with(&suffix) {
        name.to_owned()
    } else {
        format!("{name}{suffix}")
    }
}

pub const fn default_name(kind: OfficeKind) -> &'static str {
    match kind {
        OfficeKind::Document => "Untitled document",
        OfficeKind::Spreadsheet => "Untitled spreadsheet",
        OfficeKind::Presentation => "Untitled presentation",
        OfficeKind::Pdf => "Untitled PDF",
    }
}

pub async fn create_file(
    cloud: &Cloud,
    user_id: i64,
    parent_id: i64,
    name: &str,
    bytes: Vec<u8>,
) -> Result<Entry> {
    let limit = cloud.files.upload_limit(user_id, parent_id).await?;
    let mut last = Error::AlreadyExists(name.to_owned());
    for attempt in 0..=MAX_ATTEMPTS {
        let candidate = if attempt == 0 {
            name.to_owned()
        } else {
            names::numbered(name, attempt)
        };
        let stream =
            futures_util::stream::iter([Ok::<_, std::io::Error>(Bytes::from(bytes.clone()))]);
        let blob = match cloud.files.blobs().store(stream, limit).await {
            Ok(blob) => blob,
            Err(error) => return Err(cloud.files.name_quota(parent_id, error).await.into()),
        };
        let put = Put {
            condition: Condition::MustNotExist,
            ..Put::new(parent_id, candidate, blob)
        };
        match cloud.files.put(user_id, put).await {
            Err(error @ (Error::AlreadyExists(_) | Error::Changed)) => last = error,
            outcome => return Ok(outcome?.entry),
        }
    }

    Err(last.into())
}

pub fn template_bytes(kind: OfficeKind, id: &str) -> Option<&'static [u8]> {
    macro_rules! catalog {
        ($($format:ident, $extension:literal => [$($name:literal),+]),+ $(,)?) => {
            match (kind, id) {
                $($(
                    (OfficeKind::$format, concat!($name, "-en")) => Some(include_bytes!(concat!("../../resources/templates/", $name, "-en.", $extension))),
                    (OfficeKind::$format, concat!($name, "-de")) => Some(include_bytes!(concat!("../../resources/templates/", $name, "-de.", $extension))),
                )+)+
                _ => None,
            }
        };
    }
    catalog! {
        Document, "docx" => ["resume", "letter", "proposal", "report", "notes", "brochure", "newsletter", "recipe", "essay", "plan"],
        Spreadsheet, "xlsx" => ["budget", "invoice", "tracker", "schedule", "expenses", "inventory", "calendar", "grades"],
        Presentation, "pptx" => ["pitch", "lesson", "portfolio", "project", "training", "review"],
    }
}
