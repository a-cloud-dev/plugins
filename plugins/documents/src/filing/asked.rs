use acloud::prelude::*;

use super::{Language, Plan, Proposal, keep, noted, tried};

#[data]
pub struct NewFiling {
    pub folder: Option<String>,
    pub pattern: String,
    pub language: Language,
}

#[data]
pub struct Trying {
    pub pattern: String,
    pub language: Language,
    pub ids: String,
}

pub fn keep_new(new: &NewFiling) -> Result<()> {
    let folder = match &new.folder {
        Some(folder) => folder.clone(),
        None => noted(&me()?.id)?
            .map(|plan| plan.folder)
            .ok_or_else(|| Error::invalid("choose a folder"))?,
    };
    keep(&folder, &new.pattern, new.language)
}

pub fn tried_with(trying: &Trying) -> Result<Vec<Proposal>> {
    let plan = Plan {
        folder: String::new(),
        name: String::new(),
        text: trying.pattern.clone(),
        language: trying.language,
    };
    tried(&plan, &trying.ids)
}
