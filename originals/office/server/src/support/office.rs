use acloud_api as api;
use acloud_core::files::Entry;
use acloud_office::{OfficeError, OfficeKind, OpenMeta};

use crate::http::Failure;

pub const MAX_MODEL_BYTES: u64 = 48 * 1024 * 1024;
pub const MAX_CELLS: u64 = 1_500_000;
pub const MAX_PARAGRAPHS: u64 = 100_000;
pub const MAX_SLIDES: u64 = 500;
pub const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;
pub const CHECKPOINT_SECONDS: u64 = 600;
pub use crate::support::file_save::RUNNING_WINDOW_SECONDS;

pub const fn limits() -> api::OfficeLimits {
    api::OfficeLimits {
        max_model_bytes: MAX_MODEL_BYTES,
        max_cells: MAX_CELLS,
        max_paragraphs: MAX_PARAGRAPHS,
        max_slides: MAX_SLIDES,
        max_image_bytes: MAX_IMAGE_BYTES,
        checkpoint_seconds: CHECKPOINT_SECONDS,
    }
}

pub const ENABLED: [OfficeKind; 4] = [
    OfficeKind::Document,
    OfficeKind::Spreadsheet,
    OfficeKind::Presentation,
    OfficeKind::Pdf,
];

pub fn kind_of(entry: &Entry) -> Option<OfficeKind> {
    if entry.node.is_dir {
        return None;
    }
    OfficeKind::of_name(&entry.name).filter(|kind| ENABLED.contains(kind))
}

pub fn is_macro_mismatch(meta: &OpenMeta, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    meta.has_macros
        && !(lower.ends_with(".docm") || lower.ends_with(".xlsm") || lower.ends_with(".pptm"))
}

pub const fn summary(meta: &OpenMeta) -> api::OfficeSummary {
    api::OfficeSummary {
        model_bytes: meta.model_bytes,
        cells: meta.summary.cells,
        paragraphs: meta.summary.paragraphs,
        slides: meta.summary.slides,
    }
}

pub const fn is_too_large(meta: &OpenMeta) -> bool {
    meta.model_bytes > MAX_MODEL_BYTES
        || meta.summary.cells > MAX_CELLS
        || meta.summary.paragraphs > MAX_PARAGRAPHS
        || meta.summary.slides > MAX_SLIDES
}

pub fn reason(code: api::ReadOnlyCode, message: &str) -> api::ReadOnlyReason {
    api::ReadOnlyReason {
        code,
        message: message.to_owned(),
    }
}

pub fn failure(error: &OfficeError) -> Failure {
    tracing::warn!(%error, "an office conversion failed");
    match error {
        OfficeError::Model(detail) if detail.starts_with("unknown opaque reference") => {
            Failure::invalid("model", "unknown_reference")
        }
        OfficeError::Model(_) => Failure::invalid("model", "invalid_model"),
        OfficeError::Package(_)
        | OfficeError::Xml(_)
        | OfficeError::Unsafe(_)
        | OfficeError::Missing(_) => Failure::invalid("file", "unreadable_file"),
        OfficeError::Limit(_) => laravel::abort_with(413, "too_large").into(),
        OfficeError::Busy => laravel::abort_with(429, "busy").into(),
        OfficeError::TimedOut => laravel::abort_with(504, "timeout").into(),
        OfficeError::Child(_) | OfficeError::Io(_) => {
            laravel::abort_with(500, "converter_failed").into()
        }
    }
}
