use acloud::prelude::*;

#[data]
#[derive(Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    Combine,
    Scan,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Self::Combine => "combine",
            Self::Scan => "scan",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        [Self::Combine, Self::Scan]
            .into_iter()
            .find(|tool| tool.name() == name)
    }
}
