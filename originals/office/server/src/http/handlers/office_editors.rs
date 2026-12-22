use acloud_api as api;
use acloud_core::Cloud;
use acloud_core::files::Entry;
use acloud_core::iam::catalogue::{OFFICE_EDIT, OFFICE_VIEW};
use acloud_core::iam::{Kind as IamKind, Resource};
use acloud_office::OfficeKind;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::services::Office;
use crate::services::office::Remembered;
use crate::support::office as shared;
use crate::support::{Account, views};

struct Loaded {
    read_only: Option<api::ReadOnlyReason>,
    kept: Vec<api::KeptContent>,
    summary: api::OfficeSummary,
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    office: Inject<Office>,
) -> Result<Page> {
    let user_id = account.user.id;
    let entry = cloud.files.find(user_id, id).await?;
    let kind = shared::kind_of(&entry).ok_or_else(|| laravel::abort(404))?;
    let node = Resource {
        kind: IamKind::Node,
        id,
    };
    cloud.iam.require(user_id, OFFICE_VIEW, node).await?;
    let can_edit = cloud.iam.decide(user_id, OFFICE_EDIT, node).await?.allowed;
    let permission = if can_edit {
        api::OfficePermission::Edit
    } else {
        api::OfficePermission::View
    };
    let is_blank = entry.node.size == 0;
    let loaded = if kind == OfficeKind::Pdf {
        pdf_loaded()
    } else {
        load(&cloud, &office, &entry, kind, is_blank, user_id).await
    };
    let is_locked =
        permission == api::OfficePermission::Edit && cloud.files.is_locked_for(user_id, id).await?;
    let read_only = restriction(permission, is_locked, loaded.read_only);
    let editor = api::OfficeEditor {
        file: views::file_entry(&entry),
        parent_id: entry.node.parent_id,
        kind,
        permission,
        revision: entry.node.etag.clone(),
        blank: is_blank,
        read_only,
        kept: loaded.kept,
        limits: shared::limits(),
        summary: loaded.summary,
    };

    Ok(inertia::render("office/Editor", props! { editor }))
}

fn pdf_loaded() -> Loaded {
    Loaded {
        read_only: None,
        kept: Vec::new(),
        summary: api::OfficeSummary {
            model_bytes: 0,
            cells: 0,
            paragraphs: 0,
            slides: 0,
        },
    }
}

fn restriction(
    permission: api::OfficePermission,
    is_locked: bool,
    content: Option<api::ReadOnlyReason>,
) -> Option<api::ReadOnlyReason> {
    if permission == api::OfficePermission::View {
        return Some(shared::reason(api::ReadOnlyCode::Viewer, "viewer"));
    }
    if is_locked {
        return Some(shared::reason(api::ReadOnlyCode::Locked, "locked"));
    }
    content
}

async fn load(
    cloud: &Cloud,
    office: &Office,
    entry: &Entry,
    kind: OfficeKind,
    is_blank: bool,
    user_id: i64,
) -> Loaded {
    let empty = api::OfficeSummary {
        model_bytes: 0,
        cells: 0,
        paragraphs: 0,
        slides: 0,
    };
    if is_blank {
        let read_only = office
            .blank_model(user_id, kind)
            .await
            .err()
            .map(|_| shared::reason(api::ReadOnlyCode::CannotKeep, "examination_failed"));
        return Loaded {
            read_only,
            kept: Vec::new(),
            summary: empty,
        };
    }
    let outcome = match (entry.node.blob.as_deref(), cloud.files.blobs()) {
        (Some(blob), blobs) => match blobs.path(blob) {
            Ok(path) => office.opened(user_id, &path, blob, kind).await.ok(),
            Err(_) => None,
        },
        (None, _) => None,
    };
    match outcome {
        Some(Remembered::Ok(meta)) => from_meta(&meta, &entry.name),
        Some(Remembered::Failed { code, message }) => {
            tracing::info!(%code, %message, "an office file was refused");
            let reason = if code == "limit" {
                shared::reason(api::ReadOnlyCode::TooLarge, "too_large")
            } else {
                shared::reason(api::ReadOnlyCode::CannotKeep, "unreadable_file")
            };
            Loaded {
                read_only: Some(reason),
                kept: Vec::new(),
                summary: empty,
            }
        }
        None => Loaded {
            read_only: Some(shared::reason(
                api::ReadOnlyCode::CannotKeep,
                "examination_failed",
            )),
            kept: Vec::new(),
            summary: empty,
        },
    }
}

fn from_meta(meta: &acloud_office::OpenMeta, name: &str) -> Loaded {
    let read_only = if shared::is_too_large(meta) {
        Some(shared::reason(api::ReadOnlyCode::TooLarge, "too_large"))
    } else if shared::is_macro_mismatch(meta, name) {
        Some(shared::reason(
            api::ReadOnlyCode::CannotKeep,
            "macros_not_enabled",
        ))
    } else {
        meta.read_only
            .as_deref()
            .map(|message| shared::reason(api::ReadOnlyCode::CannotKeep, message))
    };
    Loaded {
        read_only,
        kept: meta.kept.clone(),
        summary: shared::summary(meta),
    }
}
