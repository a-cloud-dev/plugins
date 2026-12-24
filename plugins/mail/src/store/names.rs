use acloud::db::statement;
use acloud::prelude::*;

use super::tables::{Address, NewAddress};
use super::turn::Turn;

const MOST_TRIES: u32 = 1000;
const LONGEST: usize = 40;
const RESERVED: [&str; 14] = [
    "abuse",
    "admin",
    "administrator",
    "hostmaster",
    "info",
    "mailer-daemon",
    "no-reply",
    "noreply",
    "postmaster",
    "root",
    "security",
    "support",
    "webmaster",
    "www",
];

#[derive(Settings)]
struct Options {
    #[setting(default = "")]
    domains: String,
    #[setting(default = "")]
    server: String,
}

pub fn host() -> Result<String> {
    let named = Options::load()?.server.trim().to_ascii_lowercase();
    if super::parse_address(&format!("a@{named}")).is_some() {
        return Ok(named);
    }
    let first = domains()?.into_iter().next();
    Ok(first.map_or_else(|| "localhost".to_owned(), |name| format!("mail.{name}")))
}

pub fn domains() -> Result<Vec<String>> {
    let named = Options::load()?.domains;
    let all = named
        .split([',', ' ', ';'])
        .map(|name| name.trim().trim_end_matches('.').to_ascii_lowercase())
        .filter(|name| super::parse_address(&format!("a@{name}")).is_some());
    Ok(all.collect())
}

fn letters(c: char) -> String {
    let plain = match c {
        'ä' | 'æ' => "ae",
        'ö' | 'œ' => "oe",
        'ü' => "ue",
        'ß' => "ss",
        'à' | 'á' | 'â' | 'ã' | 'å' | 'ą' => "a",
        'ç' | 'ć' | 'č' => "c",
        'è' | 'é' | 'ê' | 'ë' | 'ę' | 'ě' => "e",
        'ì' | 'í' | 'î' | 'ï' | 'ı' => "i",
        'ł' => "l",
        'ñ' | 'ń' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ø' => "o",
        'ř' => "r",
        'ś' | 'š' | 'ş' => "s",
        'ù' | 'ú' | 'û' | 'ů' => "u",
        'ý' | 'ÿ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        c if c.is_ascii_alphanumeric() => return c.to_string(),
        c if c.is_alphanumeric() => "",
        _ => ".",
    };
    plain.to_owned()
}

fn local(name: &str) -> String {
    let all: String = name.to_lowercase().chars().map(letters).collect();
    let parts: Vec<&str> = all.split('.').filter(|part| !part.is_empty()).collect();
    let mut joined = parts.join(".");
    joined.truncate(LONGEST);
    let joined = joined.trim_end_matches('.');
    match joined.is_empty() || RESERVED.contains(&joined) {
        true => "person".to_owned(),
        false => joined.to_owned(),
    }
}

fn is_free(domain: &str, local: &str) -> Result<bool> {
    let found = statement("SELECT 1 FROM address WHERE domain = $1 AND local = $2")
        .bind(domain.to_owned())
        .bind(local.to_owned())
        .one::<(i32,)>()?;
    Ok(found.is_none())
}

pub fn addresses(person: &str) -> Result<Vec<String>> {
    let known = domains()?;
    let mut all = Address::query()
        .filter(Address::PERSON.eq(person.to_owned()))
        .order_by("id")
        .all()?;
    all.retain(|one| one.local != "*" && known.contains(&one.domain));
    all.sort_by_key(|one| !one.main);
    let texts = all
        .into_iter()
        .map(|one| format!("{}@{}", one.local, one.domain));
    Ok(texts.collect())
}

pub fn give(person: &str, name: &str) -> Result<Vec<String>> {
    let found = addresses(person)?;
    let Some(domain) = domains()?.into_iter().next().filter(|_| found.is_empty()) else {
        return Ok(found);
    };
    Turn::take(person)?;
    if !addresses(person)?.is_empty() {
        return addresses(person);
    }
    let first = local(name);
    for number in 1..MOST_TRIES {
        let local = match number {
            1 => first.clone(),
            number => format!("{first}{number}"),
        };
        if !is_free(&domain, &local)? {
            continue;
        }
        let made = acloud::db::attempt(|| {
            Address::insert(NewAddress {
                domain: domain.clone(),
                local,
                person: person.to_owned(),
                main: true,
            })
        });
        match made {
            Err(error) if error.kind() == acloud::ErrorKind::Conflict => {}
            made => {
                made?;
                break;
            }
        }
    }
    addresses(person)
}

#[cfg(test)]
mod tests {
    use super::local;

    #[test]
    fn a_name_becomes_an_address() {
        for (name, wanted) in [
            ("Ada Berg", "ada.berg"),
            ("Jürgen Größe-Łuk", "juergen.groesse.luk"),
            ("李雷", "person"),
            ("Admin", "person"),
            ("", "person"),
        ] {
            assert_eq!(local(name), wanted, "{name}");
        }
    }
}
