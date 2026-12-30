mod again;
mod check;
mod flow;

use std::collections::BTreeMap;

use acloud::prelude::*;

pub use again::{offered, with_gone};
pub use check::{Wrong, is_sound, wrong_with};
pub use flow::{filled_in, spoken, walk};

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Place {
    pub street: String,
    pub postcode: String,
    pub city: String,
    pub country: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Sent {
    pub id: String,
    pub name: String,
    pub size: u64,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Value {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub lines: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Sent>,
}

pub type Values = BTreeMap<String, Value>;

impl Place {
    pub fn parts(&self) -> [&str; 4] {
        [&self.street, &self.postcode, &self.city, &self.country]
    }
}

impl Value {
    pub fn is_empty(&self) -> bool {
        let is_blank = |text: &str| text.trim().is_empty();
        self.text.as_deref().is_none_or(is_blank)
            && self.picks.is_empty()
            && self.other.is_none()
            && self.number.is_none()
            && self.files.is_empty()
            && self.lines.values().all(Vec::is_empty)
            && self
                .place
                .as_ref()
                .is_none_or(|place| place.parts().into_iter().all(is_blank))
    }
}
