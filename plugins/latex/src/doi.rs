use std::time::Duration;

use acloud::fetch;
use acloud::prelude::*;

use crate::language::refuse;

const PATIENCE: Duration = Duration::from_secs(20);
const MOST_DOI: usize = 300;
const MOST_ENTRY: usize = 64 * 1024;

#[derive(Settings)]
struct Options {
    #[setting(default = false)]
    sources_by_doi: bool,
    #[setting(default = false)]
    code_hosts: bool,
    #[setting(default = false)]
    zotero: bool,
}

pub fn has_zotero() -> Result<bool> {
    Ok(Options::load()?.zotero)
}

pub fn has_code() -> Result<bool> {
    Ok(Options::load()?.code_hosts)
}

pub fn is_on() -> Result<bool> {
    Ok(Options::load()?.sources_by_doi)
}

fn clean(given: &str) -> Option<&str> {
    let given = given.trim();
    let (register, rest) = given.strip_prefix("10.")?.split_once('/')?;
    let is_register = register.len() >= 4
        && register
            .chars()
            .all(|one| one.is_ascii_digit() || one == '.');
    let is_rest = !rest.is_empty()
        && rest
            .chars()
            .all(|one| one.is_ascii_graphic() && !"\"<>\\^`{|}".contains(one));
    let is_plain = !rest.split('/').any(|part| part == "." || part == "..");
    (is_register && is_rest && is_plain && given.len() <= MOST_DOI).then_some(given)
}

fn address(doi: &str) -> String {
    let mut address = "https://doi.org/".to_owned();
    for one in doi.chars() {
        match one {
            '%' => address.push_str("%25"),
            '?' => address.push_str("%3F"),
            '#' => address.push_str("%23"),
            _ => address.push(one),
        }
    }
    address
}

pub fn entry(given: &str) -> Result<String> {
    if !is_on()? {
        return Err(refuse(
            "The administrator has not allowed this",
            "Das ist von der Verwaltung nicht erlaubt",
        ));
    }
    let doi = clean(given).ok_or_else(|| refuse("This is not a DOI", "Das ist kein DOI"))?;
    let none = || {
        refuse(
            "Nothing was found under this DOI",
            "Unter diesem DOI wurde nichts gefunden",
        )
    };
    let reply = fetch::get(address(doi))
        .header("Accept", "application/x-bibtex")
        .timeout(PATIENCE)
        .send();
    let reply = reply.map_err(|_| {
        refuse(
            "doi.org does not answer. Try again later",
            "doi.org antwortet nicht. Versuch es später noch einmal",
        )
    })?;
    if !reply.is_success() {
        return Err(none());
    }
    let text = String::from_utf8(reply.bytes()?).map_err(|_| none())?;
    let text = text.trim();
    let is_entry = text.starts_with('@') && text.len() <= MOST_ENTRY;
    is_entry.then(|| text.to_owned()).ok_or_else(none)
}
