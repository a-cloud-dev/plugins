use acloud::prelude::*;
use acloud::{Timestamp, servers};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

const KNOWN: [&str; 3] = [
    "calendar.google.com",
    "outlook.live.com",
    "outlook.office365.com",
];
const DAYS: &str = "days:";
const LONGEST: usize = 2048;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Web(String),
    Days {
        country: String,
        region: String,
        has_school: bool,
    },
}

fn is_code(text: &str) -> bool {
    text.len() <= 20
        && text
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-')
}

pub fn is_country(text: &str) -> bool {
    text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_uppercase())
}

pub fn year() -> i64 {
    let day = Timestamp::now().unix_seconds().div_euclid(86_400);
    1970 + day * 400 / 146_097
}

fn host(address: &str) -> Option<&str> {
    let rest = address.strip_prefix("https://")?;
    let place = rest.split(['/', '?', '#']).next()?;
    let is_plain = place
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b':'));
    (is_plain && place.contains('.')).then_some(place)
}

fn embedded(address: &str) -> Option<String> {
    let rest = address.strip_prefix("https://calendar.google.com/calendar/")?;
    let (page, query) = rest.split_once('?')?;
    if !page.contains("embed") {
        return None;
    }
    let id = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("src="))?;
    Some(format!(
        "https://calendar.google.com/calendar/ical/{id}/public/basic.ics"
    ))
}

impl Source {
    pub fn web(typed: &str) -> Result<Self> {
        let typed = typed.trim();
        let rest = typed.split_once("://").map_or(typed, |(_, rest)| rest);
        let address = format!("https://{rest}");
        let is_good = host(&address).is_some()
            && address.len() <= LONGEST
            && !address.chars().any(|c| c.is_whitespace() || c.is_control());
        if !is_good {
            return Err(Error::invalid("this is no address of a calendar"));
        }
        Ok(Self::Web(embedded(&address).unwrap_or(address)))
    }

    pub fn days(country: &str, region: &str, has_school: bool) -> Result<Self> {
        let belongs = region.is_empty() || region.starts_with(&format!("{country}-"));
        if !is_country(country) || !is_code(region) || !belongs {
            return Err(Error::invalid("unknown country or region"));
        }
        Ok(Self::Days {
            country: country.to_owned(),
            region: region.to_owned(),
            has_school,
        })
    }

    pub fn read(kept: &str) -> Self {
        let mut parts = kept.strip_prefix(DAYS).unwrap_or_default().split(':');
        match (parts.next(), parts.next(), parts.next()) {
            (Some(country), Some(region), Some(school)) => Self::Days {
                country: country.to_owned(),
                region: region.to_owned(),
                has_school: school == "school",
            },
            _ => Self::Web(kept.to_owned()),
        }
    }

    pub fn kept(&self) -> String {
        match self {
            Self::Web(address) => address.clone(),
            Self::Days {
                country,
                region,
                has_school,
            } => {
                let school = if *has_school { "school" } else { "" };
                format!("{DAYS}{country}:{region}:{school}")
            }
        }
    }

    pub fn host(&self) -> Option<&str> {
        match self {
            Self::Web(address) => host(address),
            Self::Days { .. } => None,
        }
    }

    pub fn is_reachable(&self) -> Result<bool> {
        let Some(wanted) = self.host() else {
            return Ok(true);
        };
        let wanted = wanted.strip_suffix(":443").unwrap_or(wanted);
        if KNOWN.iter().any(|known| known.eq_ignore_ascii_case(wanted)) {
            return Ok(true);
        }
        let entered = servers::list("calendars")?;
        Ok(entered.iter().any(|server| {
            let address = server.url("");
            host(&address).is_some_and(|known| known.eq_ignore_ascii_case(wanted))
        }))
    }
}

pub fn escaped(text: &str) -> String {
    utf8_percent_encode(text, NON_ALPHANUMERIC).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web(typed: &str) -> Option<String> {
        Source::web(typed).ok().map(|source| source.kept())
    }

    #[test]
    fn an_address_is_taken_however_it_is_copied() {
        let good = "https://example.org/a.ics?key=1";
        for typed in [
            good,
            "webcal://example.org/a.ics?key=1",
            " http://example.org/a.ics?key=1 ",
            "example.org/a.ics?key=1",
        ] {
            assert_eq!(web(typed).as_deref(), Some(good), "{typed}");
        }
        for typed in [
            "",
            "calendar",
            "https://",
            "https://a b.org/x",
            "https://me:pw@example.org/",
        ] {
            assert_eq!(web(typed), None, "{typed}");
        }
    }

    #[test]
    fn the_address_of_a_page_of_google_leads_to_its_calendar() {
        let page =
            "https://calendar.google.com/calendar/embed?src=club%40example.org&ctz=Europe%2FBerlin";
        let feed = "https://calendar.google.com/calendar/ical/club%40example.org/public/basic.ics";
        assert_eq!(web(page).as_deref(), Some(feed));
    }

    #[test]
    fn a_source_is_read_as_it_was_kept() {
        let web = Source::Web("https://example.org/a.ics".to_owned());
        let days = Source::days("DE", "DE-BY", true).unwrap();
        for source in [web, days, Source::days("SE", "", false).unwrap()] {
            assert_eq!(Source::read(&source.kept()), source);
        }
        assert!(Source::days("DE", "AT-1", false).is_err());
        assert!(Source::days("DE:", "", false).is_err());
    }
}
