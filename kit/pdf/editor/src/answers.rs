use crate::formats::{reads, rule};
use crate::measures::shown;
use crate::wants::works;
use pdf_pages::hex;
use pdfcraft_engine::{Document, EditError, EditNotice, FormField, FormFieldKind, field_flags};
use pdfcraft_forms::FormError;
use serde_json::{Value, json};

const ALL_GREY: &str = "needed converting";

pub fn trouble(error: &EditError) -> String {
    let code = match error {
        EditError::ReadOnly(_) => "read_only",
        EditError::NotPermitted(_) => "not_permitted",
        EditError::WrongPassword => "password_wrong",
        EditError::Protection(_) => "protection",
        EditError::Signed | EditError::SignedRewrite(_) => "signed",
        EditError::NothingToUndo | EditError::NothingToRedo => "nothing",
        EditError::Form(FormError::Format(_)) => "format",
        EditError::Form(FormError::Rejected(_)) => "range",
        EditError::Cancelled => "cancelled",
        EditError::Edit(cause) if cause.to_string().ends_with(ALL_GREY) => "all_grey",
        _ => "failed",
    };
    format!("{code}: {error}")
}

pub fn notices(document: &Document) -> Vec<Value> {
    document
        .edit_notices
        .iter()
        .map(|notice| match notice {
            EditNotice::Undrawn(text) => {
                json!({ "kind": "undrawn", "letter": text.ch.to_string(), "page": text.page })
            }
            EditNotice::BackdropsLeftOff { pages } => {
                json!({ "kind": "backdrops", "pages": pages })
            }
            EditNotice::RedactionElsewhere(places) => json!({
                "kind": "elsewhere",
                "bookmarks": places.bookmarks,
                "attachments": places.attachments,
                "comments": places.comments,
                "unsearched": places.unsearched,
            }),
            EditNotice::RedactionIdentification(_) => json!({ "kind": "standard" }),
        })
        .collect()
}

pub fn state(document: &Document, changed: bool) -> Value {
    json!({
        "changed": changed,
        "undo": document.can_undo().is_some(),
        "redo": document.can_redo().is_some(),
        "signed": document.is_signed(),
        "readOnly": document.read_only_reason,
        "redactions": document.redaction_marks(),
        "allows": {
            "change": document.allows_modification(),
            "comment": document.allows_annotation(),
            "fill": document.allows_form_filling(),
            "arrange": document.allows_assembly(),
            "extract": document.allows_page_extraction(),
            "copy": document.allows_copying(),
            "print": document.allows_printing(),
            "protect": document.allows_security_change(),
        },
        "protected": document.security_summary().map(|kind| json!({ "method": kind.method, "owner": kind.owner })),
    })
}

fn kind(kind: FormFieldKind) -> &'static str {
    match kind {
        FormFieldKind::Text => "text",
        FormFieldKind::CheckBox => "check",
        FormFieldKind::Radio => "radio",
        FormFieldKind::PushButton => "button",
        FormFieldKind::Combo => "choice",
        FormFieldKind::List => "list",
        FormFieldKind::Signature => "signature",
    }
}

pub fn fields(document: &Document) -> Value {
    document
        .form
        .iter()
        .map(|field| one(document, field))
        .collect()
}

fn one(document: &Document, field: &FormField) -> Value {
    let has = |flag: u32| field.flags & flag != 0;
    let places: Vec<Value> = field
        .widgets
        .iter()
        .enumerate()
        .filter_map(|(at, widget)| {
            let page = widget.page?;
            let sheet = document.info.pages.get(page)?;
            Some(json!({
                "place": at,
                "page": page,
                "box": shown(sheet, widget.rect),
                "on": widget.on_state,
                "chosen": widget.on_state.is_some() && widget.on_state == widget.state,
                "hidden": widget.hidden,
                "round": widget.round,
            }))
        })
        .collect();
    let options: Vec<Value> = field
        .options
        .iter()
        .map(|(value, name)| json!({ "value": value, "name": name }))
        .collect();
    let color = document
        .field_look(&field.name)
        .map(|look| hex(look.text.map(|part| part as f32)));
    let is_signed = field.kind == FormFieldKind::Signature
        && document
            .signatures
            .iter()
            .any(|held| held.signed && held.field == field.name);
    json!({
        "name": field.name,
        "kind": kind(field.kind),
        "signed": is_signed,
        "value": field.value,
        "reads": reads(field),
        "rule": rule(field),
        "works": works(field),
        "script": field.actions.unsupported.contains(&"calculate"),
        "hint": field.tooltip,
        "places": places,
        "options": options,
        "most": field.max_len,
        "color": color,
        "readOnly": has(field_flags::READ_ONLY),
        "needed": has(field_flags::REQUIRED),
        "manyLines": field.kind == FormFieldKind::Text && has(field_flags::MULTILINE),
        "secret": field.kind == FormFieldKind::Text && has(field_flags::PASSWORD),
        "editable": field.kind == FormFieldKind::Combo && has(field_flags::EDIT),
        "several": field.kind == FormFieldKind::List && has(field_flags::MULTI_SELECT),
        "comb": field.kind == FormFieldKind::Text && has(field_flags::COMB),
    })
}
