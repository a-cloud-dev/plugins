use acloud::prelude::*;

use crate::archive::archive;
use crate::folded::folded;
use crate::own::{OwnField, fields};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Sender,
    Kind,
    Tag,
    Name,
    Text,
    Day,
    Added,
    Amount,
    Number,
    Folder,
    Archive,
}

type Names = (Place, [&'static str; 2], &'static [&'static str]);

pub const PLACES: [Names; 11] = [
    (Place::Sender, ["sender", "absender"], &["correspondent"]),
    (Place::Kind, ["kind", "art"], &["type", "document_type"]),
    (Place::Tag, ["tag", "schlagwort"], &["tags", "schlagworter"]),
    (Place::Day, ["date", "datum"], &["created"]),
    (Place::Amount, ["amount", "betrag"], &[]),
    (Place::Number, ["number", "nummer"], &[]),
    (Place::Folder, ["folder", "ordner"], &[]),
    (Place::Name, ["file", "datei"], &["title", "titel"]),
    (Place::Text, ["text", "inhalt"], &["content"]),
    (Place::Added, ["added", "hinzugefügt"], &[]),
    (
        Place::Archive,
        ["archive", "archiv"],
        &["asn", "archivnummer", "archive_serial_number"],
    ),
];

pub enum Named<'a> {
    Place(Place),
    Own(&'a OwnField),
}

pub struct Known {
    pub fields: Vec<OwnField>,
    pub has_archive: bool,
}

fn place(name: &str) -> Option<Place> {
    let is_it = |(_, both, more): &&Names| {
        both.iter().any(|one| folded(one) == name) || more.contains(&name)
    };
    PLACES.iter().find(is_it).map(|(place, ..)| *place)
}

impl Known {
    pub fn of(person: &str, text: &str) -> Result<Self> {
        if !text.contains(':') {
            return Ok(Self {
                fields: Vec::new(),
                has_archive: false,
            });
        }
        Ok(Self {
            fields: fields(person)?,
            has_archive: archive(person)?.is_some(),
        })
    }

    pub fn has(&self, place: Place) -> bool {
        place != Place::Archive || self.has_archive
    }

    pub fn named(&self, name: &str) -> Option<Named<'_>> {
        let name = folded(name);
        if let Some(place) = place(&name).filter(|place| self.has(*place)) {
            return Some(Named::Place(place));
        }
        let own = self.fields.iter().find(|field| folded(&field.name) == name);
        own.map(Named::Own)
    }
}
