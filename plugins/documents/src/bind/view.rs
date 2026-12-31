use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use super::source::{beside, held, writable};
use crate::format::{Format, of};

#[data]
#[derive(Clone, Debug)]
pub struct Bound {
    pub id: i64,
    pub name: String,
    pub version: String,
}

#[acloud::view]
pub struct Binder {
    pub papers: Vec<Bound>,
    pub writable: bool,
    pub folder: Option<String>,
}

pub fn screen(ids: &str) -> Result<Answer> {
    let person = me()?.id;
    let ids: std::result::Result<Vec<i64>, _> = ids.split(',').map(str::parse).collect();
    let ids = ids.map_err(|_| Error::invalid("choose documents"))?;
    let held = held(&person, &ids)?;
    let [first, ..] = held.as_slice() else {
        return Err(Error::not_found());
    };
    if held
        .iter()
        .any(|one| of(&one.name, "") != Some(Format::Pdf))
    {
        return Err(Error::invalid("only PDF files have pages to work on"));
    }
    let page = show(&Binder {
        writable: writable(&first.file)?.is_some(),
        folder: beside(&person, first, None)?.map(|folder| folder.name),
        papers: held
            .iter()
            .map(|one| Bound {
                id: one.id,
                name: one.name.clone(),
                version: one.version.clone(),
            })
            .collect(),
    })?;
    Ok(held.iter().fold(page, |page, one| {
        page.drive_file(
            &format!("paper-{}", one.id),
            &one.file,
            Presentation::Inline,
        )
    }))
}
