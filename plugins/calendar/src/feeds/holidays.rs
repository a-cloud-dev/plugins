use std::fmt::Write;

use acloud::fetch;
use acloud::prelude::*;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::source::{escaped, is_country, year};
use super::{PATIENCE, Trouble};
use crate::ical::tree::escape;

const OPEN: &str = "https://openholidaysapi.org";
const NAGER: &str = "https://date.nager.at/api/v3";
const IN_DETAIL: [&str; 36] = [
    "AD", "AL", "AT", "BE", "BG", "BR", "BY", "CH", "CZ", "DE", "EE", "ES", "FR", "HR", "HU", "IE",
    "IT", "LI", "LT", "LU", "LV", "MC", "MD", "MT", "MX", "NL", "PL", "PT", "RO", "RS", "SE", "SI",
    "SK", "SM", "VA", "ZA",
];
const MOST_REGIONS_NAMED: usize = 30;

#[derive(Deserialize)]
struct Text {
    language: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Place {
    #[serde(default)]
    short_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Detailed {
    id: String,
    start_date: String,
    end_date: String,
    name: Vec<Text>,
    #[serde(default)]
    nationwide: bool,
    #[serde(default)]
    regional_scope: String,
    #[serde(default)]
    subdivisions: Vec<Place>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Simple {
    date: String,
    local_name: String,
    name: String,
    counties: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct Division {
    code: String,
    name: Vec<Text>,
}

#[acloud::data]
pub struct Region {
    pub code: String,
    pub name: String,
}

struct Day {
    uid: String,
    from: String,
    to: String,
    title: String,
    places: Vec<String>,
}

fn asked<T: DeserializeOwned>(address: &str) -> Result<T, Trouble> {
    let reply = fetch::get(address).timeout(PATIENCE).send();
    let reply = reply.map_err(|error| Trouble::of(&error))?;
    if reply.status == 204 {
        return acloud::serde_json::from_str("[]").map_err(|_| Trouble::Unreadable);
    }
    if !reply.is_success() {
        return Err(Trouble::Missing);
    }
    reply.json().map_err(|_| Trouble::Unreadable)
}

fn told(texts: &[Text], language: &str) -> String {
    let of = |code: &str| {
        let found = texts
            .iter()
            .find(|text| text.language.eq_ignore_ascii_case(code));
        found.map(|text| text.text.clone())
    };
    let any = || texts.first().map(|text| text.text.clone());
    of(language)
        .or_else(|| of("EN"))
        .or_else(any)
        .unwrap_or_default()
}

fn detailed(found: Detailed, language: &str, region: &str) -> Day {
    let is_all = found.nationwide || (!region.is_empty() && found.regional_scope != "Local");
    let mut places: Vec<String> = found
        .subdivisions
        .into_iter()
        .map(|place| place.short_name)
        .filter(|name| !is_all && !name.is_empty())
        .collect();
    places.sort();
    Day {
        uid: format!("{}@openholidaysapi.org", found.id),
        from: found.start_date,
        to: found.end_date,
        title: told(&found.name, language),
        places,
    }
}

fn simple(country: &str, found: Simple, language: &str) -> Day {
    let english = found.name.replace(|c: char| !c.is_ascii_alphanumeric(), "");
    let is_english = language.eq_ignore_ascii_case("en");
    Day {
        uid: format!("{country}-{}-{english}@date.nager.at", found.date),
        from: found.date.clone(),
        to: found.date,
        title: if is_english {
            found.name
        } else {
            found.local_name
        },
        places: found.counties.unwrap_or_default(),
    }
}

fn next_day(date: &str) -> Option<String> {
    let day = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    Some(day.succ_opt()?.format("%Y%m%d").to_string())
}

fn write(out: &mut String, day: &Day) {
    let Some(end) = next_day(&day.to) else {
        return;
    };
    let start = day.from.replace('-', "");
    let title = escape(&day.title);
    let is_regional = !day.places.is_empty();
    let suffix = if is_regional { " (regional)" } else { "" };
    let _ = write!(
        out,
        "BEGIN:VEVENT\r\nUID:{}\r\nDTSTART;VALUE=DATE:{start}\r\nDTEND;VALUE=DATE:{end}\r\nSUMMARY:{title}{suffix}\r\nTRANSP:TRANSPARENT\r\n",
        day.uid
    );
    if is_regional {
        let named = day.places.iter().take(MOST_REGIONS_NAMED);
        let named: Vec<&str> = named.map(String::as_str).collect();
        let more = if day.places.len() > named.len() {
            ", …"
        } else {
            ""
        };
        let places = escape(&format!("{}{more}", named.join(", ")));
        let _ = write!(out, "DESCRIPTION:{places}\r\n");
    }
    out.push_str("END:VEVENT\r\n");
}

fn from_open(
    country: &str,
    region: &str,
    school: bool,
    language: &str,
) -> Result<Vec<Day>, Trouble> {
    let (first, last) = (year() - 1, year() + 1);
    let kinds: &[&str] = if school {
        &["PublicHolidays", "SchoolHolidays"]
    } else {
        &["PublicHolidays"]
    };
    let place = if region.is_empty() {
        String::new()
    } else {
        format!("&subdivisionCode={}", escaped(region))
    };
    let mut all = Vec::new();
    for kind in kinds {
        let address = format!(
            "{OPEN}/{kind}?countryIsoCode={country}&validFrom={first}-01-01&validTo={last}-12-31{place}"
        );
        let found: Vec<Detailed> = asked(&address)?;
        all.extend(found.into_iter().map(|one| detailed(one, language, region)));
    }
    Ok(all)
}

fn from_nager(country: &str, language: &str) -> Result<Vec<Day>, Trouble> {
    let mut all = Vec::new();
    for year in year() - 1..=year() + 1 {
        let address = format!("{NAGER}/PublicHolidays/{year}/{country}");
        let found: Vec<Simple> = asked(&address)?;
        all.extend(found.into_iter().map(|one| simple(country, one, language)));
    }
    Ok(all)
}

pub fn read(country: &str, region: &str, school: bool, language: &str) -> Result<String, Trouble> {
    let days = if IN_DETAIL.contains(&country) {
        from_open(country, region, school, language)?
    } else {
        from_nager(country, language)?
    };
    if days.is_empty() {
        return Err(Trouble::Missing);
    }
    let mut out = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n".to_owned();
    days.iter().for_each(|day| write(&mut out, day));
    out.push_str("END:VCALENDAR\r\n");
    Ok(out)
}

pub fn regions(country: &str, language: &str) -> Result<Vec<Region>, Trouble> {
    if !is_country(country) || !IN_DETAIL.contains(&country) {
        return Ok(Vec::new());
    }
    let address = format!("{OPEN}/Subdivisions?countryIsoCode={country}");
    let found: Vec<Division> = asked(&address)?;
    let mut all: Vec<Region> = found
        .into_iter()
        .map(|one| Region {
            name: told(&one.name, language),
            code: one.code,
        })
        .collect();
    all.sort_by_key(|region| crate::plain::plain(&region.name));
    Ok(all)
}
