use super::model::{ContactFields, ContactPatch};
use crate::{Error, Result};

const MAX_TEXT: usize = 20_000;
const MAX_ENTRIES: usize = 100;
const MAX_LABEL: usize = 100;

fn bad(field: &'static str, reason: &str) -> Error {
    Error::invalid(field, reason)
}

fn text(field: &'static str, value: Option<&String>, limit: usize) -> Result<()> {
    if value.is_some_and(|text| text.len() > limit || text.contains('\0')) {
        return Err(bad(field, "the text is too long"));
    }
    Ok(())
}

fn line(field: &'static str, value: &str) -> Result<()> {
    if value.len() > 2_000 || value.contains(['\r', '\n', '\0']) {
        return Err(bad(field, "use a single line of at most 2000 characters"));
    }
    Ok(())
}

pub fn check_patch(patch: &ContactPatch) -> Result<()> {
    for (field, value) in [
        ("fullName", &patch.full_name),
        ("prefix", &patch.prefix),
        ("givenName", &patch.given_name),
        ("middleName", &patch.middle_name),
        ("familyName", &patch.family_name),
        ("suffix", &patch.suffix),
        ("nickname", &patch.nickname),
        ("organization", &patch.organization),
        ("jobTitle", &patch.job_title),
    ] {
        if let Some(value) = value {
            line(field, value)?;
        }
    }
    text("notes", patch.notes.as_ref(), MAX_TEXT)?;
    for list in [
        patch.emails.as_ref(),
        patch.phones.as_ref(),
        patch.urls.as_ref(),
        patch.dates.as_ref(),
        patch.custom.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        if list.len() > MAX_ENTRIES {
            return Err(bad("emails", "too many entries"));
        }
        for entry in list {
            line("emails", &entry.value)?;
            line("emails", &entry.label)?;
        }
    }
    if let Some(list) = &patch.addresses {
        if list.len() > MAX_ENTRIES {
            return Err(bad("addresses", "too many entries"));
        }
        for entry in list {
            for part in [
                &entry.label,
                &entry.street,
                &entry.locality,
                &entry.region,
                &entry.postal_code,
                &entry.country,
            ] {
                line("addresses", part)?;
            }
        }
    }
    if patch.labels.as_ref().is_some_and(|labels| {
        labels.len() > MAX_ENTRIES
            || labels.iter().any(|label| {
                label.trim().is_empty() || label.len() > MAX_LABEL || label.contains(['\r', '\n'])
            })
    }) {
        return Err(bad("labels", "use up to 100 labels of 1 to 100 characters"));
    }
    Ok(())
}

pub fn check_fields(fields: &ContactFields) -> Result<()> {
    check_patch(&super::write::full_patch(fields))
}
