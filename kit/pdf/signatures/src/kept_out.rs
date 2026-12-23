use std::sync::Arc;

use pdfcraft_cos::Document;

use crate::SignatureInfo;

const NO_KEYS: &str = "signing with a certificate is not part of this build";

#[derive(Debug, thiserror::Error)]
pub enum SignError {
    #[error("not supported: {0}")]
    Unsupported(String),
}

#[derive(Clone, Copy, Debug)]
pub enum Certificate {}

#[derive(Clone, Copy, Debug)]
pub enum DigitalId {}

pub trait TimestampAuthority {}

pub mod trust {
    #[derive(Clone, Debug)]
    pub struct TrustList {
        pub name: String,
    }
}

#[derive(Clone, Debug, Default)]
pub struct TrustStore {
    pub certs: Vec<Certificate>,
    pub lists: Vec<trust::TrustList>,
}

impl TrustStore {
    pub fn add_list(&mut self, list: trust::TrustList) {
        self.remove_list(&list.name);
        self.lists.push(list);
    }

    pub fn remove_list(&mut self, name: &str) {
        self.lists.retain(|list| list.name != name);
    }
}

#[derive(Clone, Debug, Default)]
pub struct SignOptions {
    pub date: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusCaptions {
    pub valid: String,
    pub unknown: String,
    pub invalid: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Graphic {
    Strokes(Vec<Vec<[f64; 2]>>),
    Outlines(Vec<Vec<[f64; 2]>>),
    Image {
        width: u32,
        height: u32,
        rgba: Arc<Vec<u8>>,
    },
}

pub mod dss {
    use super::{Document, NO_KEYS, SignError};

    #[derive(Clone, Debug, Default)]
    pub struct Evidence;

    pub fn embed(_: &Document, _: &Evidence) -> Result<Vec<u8>, SignError> {
        Err(SignError::Unsupported(NO_KEYS.to_owned()))
    }
}

pub fn sign(_: &Document, _: &DigitalId, _: &SignOptions) -> Result<Vec<u8>, SignError> {
    Err(SignError::Unsupported(NO_KEYS.to_owned()))
}

pub fn sign_with_timestamp(
    _: &Document,
    _: &DigitalId,
    _: &SignOptions,
    _: &dyn TimestampAuthority,
) -> Result<Vec<u8>, SignError> {
    Err(SignError::Unsupported(NO_KEYS.to_owned()))
}

pub fn timestamp_document(
    _: &Document,
    _: &dyn TimestampAuthority,
    _: &str,
) -> Result<Vec<u8>, SignError> {
    Err(SignError::Unsupported(NO_KEYS.to_owned()))
}

pub fn show_status_layers(_: &mut Document, _: &mut [SignatureInfo], _: &StatusCaptions) -> bool {
    false
}

pub fn has_status_layers(_: &Document, _: &[SignatureInfo]) -> bool {
    false
}
