//! What a program is told about address books and contacts.

use acloud_dav::{CARDDAV, Entry, Name, Value, names};

use super::books::Book;
use crate::shelf::{Head, LARGEST_CARD, Right};

pub const CONTENT_TYPE: &str = "text/vcard; charset=utf-8";

pub const DESCRIPTION: Name = Name::new(CARDDAV, "card:addressbook-description");
pub const SUPPORTED_DATA: Name = Name::new(CARDDAV, "card:supported-address-data");
pub const SUPPORTED_COLLATIONS: Name = Name::new(CARDDAV, "card:supported-collation-set");
pub const MAX_RESOURCE_SIZE: Name = Name::new(CARDDAV, "card:max-resource-size");
pub const ADDRESS_DATA: Name = Name::new(CARDDAV, "card:address-data");
pub const READ_ONLY: Name = Name::new("http://owncloud.org/ns", "oc:read-only");
pub const QUERY: Name = Name::new(CARDDAV, "card:addressbook-query");
pub const MULTIGET: Name = Name::new(CARDDAV, "card:addressbook-multiget");

const DATA: &str = "<card:address-data-type content-type=\"text/vcard\" version=\"3.0\"/><card:address-data-type content-type=\"text/vcard\" version=\"4.0\"/>";
const COLLATIONS: &str = "<card:supported-collation>i;ascii-casemap</card:supported-collation><card:supported-collation>i;unicode-casemap</card:supported-collation><card:supported-collation>i;octet</card:supported-collation>";

pub fn home(account: &str) -> Entry {
    Entry::folder(account)
}

fn title(book: &Book) -> String {
    let shelf = &book.shelf;
    if book.is_own() || shelf.owner_name.is_empty() {
        shelf.name.clone()
    } else {
        format!("{} ({})", shelf.name, shelf.owner_name)
    }
}

fn markup(text: &str) -> Value {
    Value::Markup(text.to_owned())
}

pub fn book(book: &Book, account: &str) -> Entry {
    let shelf = &book.shelf;
    let can_write = shelf.right >= Right::Edit;
    let largest = i64::try_from(LARGEST_CARD).unwrap_or(i64::MAX);
    let principal = Value::Href(vec![acloud_dav::principal(account)]);
    let entry = Entry::folder(&title(book))
        .named(&book.segment)
        .kind("<card:addressbook/>")
        .reports(&[QUERY, MULTIGET])
        .synced(&shelf.token)
        .writable(can_write)
        .prop(SUPPORTED_DATA, markup(DATA))
        .prop(SUPPORTED_COLLATIONS, markup(COLLATIONS))
        .prop(names::CURRENT_USER_PRINCIPAL, principal)
        .prop(MAX_RESOURCE_SIZE, Value::Number(largest));
    let entry = if shelf.description.is_empty() {
        entry
    } else {
        entry.prop(DESCRIPTION, Value::Text(shelf.description.clone()))
    };
    if book.is_own() {
        entry.owner(account)
    } else {
        entry.prop(READ_ONLY, Value::Number(i64::from(!can_write)))
    }
}

pub fn card(head: &Head) -> Entry {
    let size = u64::try_from(head.size).unwrap_or_default();
    Entry::file(&head.uri, &head.etag, CONTENT_TYPE, size).modified(head.changed)
}
