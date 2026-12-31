use acloud::db::statement;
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
    Note,
    Due,
}

type Names = (Place, [&'static str; 2], &'static [&'static str]);

pub const PLACES: [Names; 13] = [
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
    (Place::Note, ["note", "notiz"], &["notes", "notizen"]),
    (Place::Due, ["due", "frist"], &["deadline"]),
];

pub enum Named<'a> {
    Place(Place),
    Own(&'a OwnField),
}

pub struct Known {
    pub fields: Vec<OwnField>,
    pub has_archive: bool,
    pub has_notes: bool,
    pub has_due: bool,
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
                has_notes: false,
                has_due: false,
            });
        }
        Self::whole(person)
    }

    pub fn whole(person: &str) -> Result<Self> {
        let used = statement(
            r#"SELECT EXISTS (SELECT 1 FROM "note" n JOIN "document" d ON d."id" = n."document"
                              WHERE d."person" = $1),
                      EXISTS (SELECT 1 FROM "deadline" t JOIN "document" d ON d."id" = t."document"
                              WHERE d."person" = $1)"#,
        )
        .bind(person.to_owned())
        .one::<(bool, bool)>()?;
        let (has_notes, has_due) = used.unwrap_or_default();
        Ok(Self {
            fields: fields(person)?,
            has_archive: archive(person)?.is_some(),
            has_notes,
            has_due,
        })
    }

    pub fn has(&self, place: Place) -> bool {
        match place {
            Place::Archive => self.has_archive,
            Place::Note => self.has_notes,
            Place::Due => self.has_due,
            _ => true,
        }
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
