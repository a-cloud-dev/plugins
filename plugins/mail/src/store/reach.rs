use acloud::db::statement;
use acloud::prelude::*;

use super::names::domains;

const LONGEST: usize = 254;

pub const NOBODY: &str = "";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub local: String,
    pub domain: String,
}

impl Mark {
    pub fn text(&self) -> String {
        format!("{}@{}", self.local, self.domain)
    }
}

fn is_name(part: &str) -> bool {
    let is_letter = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    !part.is_empty()
        && part.len() <= 63
        && part.bytes().all(is_letter)
        && !part.starts_with('-')
        && !part.ends_with('-')
}

fn is_local(text: &str) -> bool {
    let is_letter =
        |byte: u8| byte.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~.".contains(&byte);
    !text.is_empty()
        && text.len() <= 64
        && text.bytes().all(is_letter)
        && text.split('.').all(|part| !part.is_empty())
}

pub fn parse_address(text: &str) -> Option<Mark> {
    let (local, domain) = text.rsplit_once('@')?;
    let domain = domain.strip_suffix('.').unwrap_or(domain);
    let is_usable = text.len() <= LONGEST
        && is_local(local)
        && domain.contains('.')
        && domain.split('.').all(is_name);
    is_usable.then(|| Mark {
        local: local.to_ascii_lowercase(),
        domain: domain.to_ascii_lowercase(),
    })
}

pub fn owner(mark: &Mark) -> Result<Option<String>> {
    if !domains()?.contains(&mark.domain) {
        return Ok(None);
    }
    let bare = mark.local.split('+').next().unwrap_or_default();
    let found = statement(
        "SELECT person, EXISTS (SELECT 1 FROM inherited i WHERE i.owner = address.person
             AND i.person = $4) FROM address WHERE domain = $1 AND local IN ($2, $3, '*')
         ORDER BY local = $2 DESC, local = $3 DESC LIMIT 1",
    )
    .bind(mark.domain.clone())
    .bind(mark.local.clone())
    .bind(bare.to_owned())
    .bind(NOBODY.to_owned())
    .one::<(String, bool)>()?;
    Ok(found.and_then(|(person, is_locked)| (!is_locked).then_some(person)))
}
