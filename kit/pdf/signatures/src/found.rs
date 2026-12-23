use pdfcraft_cos::{Dict, Document, ObjRef, Object};
use pdfcraft_forms::{Field, FieldKind, fields};

use crate::TrustStore;

#[derive(Debug, Default)]
pub struct DigestCache;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Unknown,
}

#[derive(Clone, Debug)]
pub struct SignatureInfo {
    pub field: String,
    pub signed: bool,
    pub page: Option<usize>,
    pub rect: Option<[f64; 4]>,
    pub signer: Option<String>,
    pub date: Option<String>,
    pub reason: Option<String>,
    pub location: Option<String>,
    pub revision: usize,
    pub status: Status,
    pub verdict_shown: bool,
}

pub fn list_cached(
    doc: &Document,
    _: &[u8],
    _: &TrustStore,
    _: &DigestCache,
) -> Vec<SignatureInfo> {
    let mut found: Vec<_> = fields(doc)
        .iter()
        .filter(|field| field.kind == FieldKind::Signature)
        .map(|field| of_field(doc, field))
        .collect();
    if !found.iter().any(|one| one.signed) && says_it_is_signed(doc) {
        found.extend(unattached(doc).map(|(at, dict)| describe(doc, format!("{at:?}"), &dict)));
    }
    found
}

pub fn list(doc: &Document, bytes: &[u8], trust: &TrustStore) -> Vec<SignatureInfo> {
    list_cached(doc, bytes, trust, &DigestCache)
}

pub fn has_signatures(doc: &Document) -> bool {
    list(doc, &[], &TrustStore::default())
        .iter()
        .any(|one| one.signed)
}

fn of_field(doc: &Document, field: &Field) -> SignatureInfo {
    let holder = doc.get(field.obj);
    let value = holder
        .as_dict()
        .and_then(|dict| dict.get(b"V"))
        .map(|value| doc.resolve(value));
    let empty = Dict::default();
    let dict = value.as_deref().and_then(Object::as_dict);
    let mut info = describe(doc, field.name.clone(), dict.unwrap_or(&empty));
    if let Some(widget) = field.widgets.first() {
        info.page = widget.page;
        info.rect = Some(widget.rect);
    }
    info
}

fn describe(doc: &Document, field: String, dict: &Dict) -> SignatureInfo {
    SignatureInfo {
        field,
        signed: is_filled(doc, dict),
        page: None,
        rect: None,
        signer: text(doc, dict, b"Name"),
        date: text(doc, dict, b"M"),
        reason: text(doc, dict, b"Reason"),
        location: text(doc, dict, b"Location"),
        revision: 0,
        status: Status::Unknown,
        verdict_shown: false,
    }
}

fn text(doc: &Document, dict: &Dict, key: &[u8]) -> Option<String> {
    let value = doc.resolve(dict.get(key)?);
    Some(value.as_string()?.to_text()).filter(|text| !text.is_empty())
}

fn is_filled(doc: &Document, dict: &Dict) -> bool {
    let Some(contents) = dict.get(b"Contents").map(|held| doc.resolve(held)) else {
        return false;
    };
    contents
        .as_string()
        .is_some_and(|held| held.bytes.iter().any(|byte| !matches!(byte, 0 | b'0')))
}

fn says_it_is_signed(doc: &Document) -> bool {
    let Some(catalog) = doc.root().map(|at| doc.get(at)) else {
        return false;
    };
    let Some(catalog) = catalog.as_dict() else {
        return false;
    };
    let flags = catalog.get(b"AcroForm").and_then(|form| {
        let form = doc.resolve(form);
        doc.resolve(form.as_dict()?.get(b"SigFlags")?).as_int()
    });
    flags.is_some_and(|flags| flags & 1 != 0) || catalog.contains(b"Perms")
}

fn unattached(doc: &Document) -> impl Iterator<Item = (ObjRef, Dict)> + '_ {
    doc.scan_objects().filter_map(|(at, object)| {
        let dict = object.as_dict()?;
        (dict.contains(b"ByteRange") && is_filled(doc, dict)).then(|| (at, dict.clone()))
    })
}
