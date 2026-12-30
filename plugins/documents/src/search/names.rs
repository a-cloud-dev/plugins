use acloud::prelude::*;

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
}

type Names = (Place, [&'static str; 2], &'static [&'static str]);

pub const PLACES: [Names; 10] = [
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
];

pub enum Named<'a> {
    Place(Place),
    Own(&'a OwnField),
}

pub struct Known {
    pub fields: Vec<OwnField>,
}

fn place(name: &str) -> Option<Place> {
    let is_it = |(_, both, more): &&Names| {
        both.iter().any(|one| folded(one) == name) || more.contains(&name)
    };
    PLACES.iter().find(is_it).map(|(place, ..)| *place)
}

impl Known {
    pub fn of(person: &str, text: &str) -> Result<Self> {
        let fields = if text.contains(':') {
            fields(person)?
        } else {
            Vec::new()
        };
        Ok(Self { fields })
    }

    pub fn named(&self, name: &str) -> Option<Named<'_>> {
        let name = folded(name);
        if let Some(place) = place(&name) {
            return Some(Named::Place(place));
        }
        let own = self.fields.iter().find(|field| folded(&field.name) == name);
        own.map(Named::Own)
    }
}
