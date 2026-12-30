use std::collections::HashMap;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use crate::access::Reach;
use crate::card::veiled;
use crate::filed::{self, Kind};
use crate::language::{german, say};
use crate::state::{self, Look, Looks, Sitting};
use crate::text::key;

const HEADS: [(&str, &str); 12] = [
    ("Number", "Nummer"),
    ("Name", "Name"),
    ("Email", "E-Mail"),
    ("Title", "Titel"),
    ("Department", "Abteilung"),
    ("Place", "Ort"),
    ("Phone", "Telefon"),
    ("Lead", "Leitung"),
    ("Second lead", "Zweite Leitung"),
    ("Deputy", "Vertretung"),
    ("Start day", "Eintritt"),
    ("Roles", "Rollen"),
];
const MARK: &str = "\u{feff}";

fn is_number(text: &str) -> bool {
    let is_part = |sign: char| sign.is_ascii_digit() || "+-/() .".contains(sign);
    text.contains(' ') && text.chars().all(is_part)
}

fn harmless(text: String) -> String {
    let may_be_formula = text.starts_with(['=', '+', '-', '@', '\'']) && !is_number(&text);
    if may_be_formula {
        format!("'{text}")
    } else {
        text
    }
}

fn words(look: &Look) -> Vec<String> {
    let people = look.holders.iter();
    let mut found: Vec<String> = people
        .flat_map(|one| [key(&one.address), key(&one.name)])
        .filter(|word| !word.is_empty())
        .collect();
    if look.holders.is_empty() {
        found.push(key(&look.title));
    }
    found.sort();
    found.dedup();
    found
}

struct Names<'a> {
    looks: &'a Looks,
    uses: HashMap<String, usize>,
}

impl<'a> Names<'a> {
    fn of(looks: &'a Looks) -> Self {
        let mut uses = HashMap::new();
        for word in looks.values().flat_map(words) {
            *uses.entry(word).or_default() += 1;
        }
        Self { looks, uses }
    }

    fn name(&self, seat: Option<i64>) -> String {
        let Some((id, look)) = seat.and_then(|id| Some((id, self.looks.get(&id)?))) else {
            return String::new();
        };
        let first = look.holders.first();
        let known = match first {
            Some(one) => vec![&one.address, &one.name],
            None => vec![&look.title],
        };
        let is_clear = |word: &&&String| self.uses.get(&key(word)) == Some(&1);
        known
            .iter()
            .find(is_clear)
            .map_or_else(|| id.to_string(), |word| (**word).clone())
    }
}

fn line(names: &Names<'_>, seat: i64, look: &Look, one: &Sitting) -> [String; 12] {
    [
        seat.to_string(),
        one.name.clone(),
        one.address.clone(),
        look.title.clone(),
        look.department.clone(),
        if one.name.is_empty() {
            look.place.clone()
        } else {
            one.place.clone()
        },
        one.phone.clone(),
        names.name(look.lead),
        names.name(look.second),
        names.name(look.deputy),
        one.since.clone(),
        look.roles.join(", "),
    ]
}

fn unwritable<E>(_: E) -> Error {
    Error::internal("the list cannot be written")
}

pub fn list(reach: &Reach) -> Result<Blob> {
    let looks: Looks = state::all(reach.chart.id)?
        .into_iter()
        .map(|(seat, look)| (seat, veiled(reach, seat, look)))
        .collect();
    let names = Names::of(&looks);
    let sign = if german() { b';' } else { b',' };
    let mut writer = csv::WriterBuilder::new()
        .delimiter(sign)
        .terminator(csv::Terminator::CRLF)
        .from_writer(MARK.as_bytes().to_vec());
    let heads = HEADS.map(|(en, de)| say(en, de));
    writer.write_record(heads).map_err(unwritable)?;
    let nobody = [Sitting::default()];
    for (seat, look) in &looks {
        let people = if look.holders.is_empty() {
            nobody.as_slice()
        } else {
            look.holders.as_slice()
        };
        for one in people {
            let cells = line(&names, *seat, look, one).map(harmless);
            writer.write_record(cells).map_err(unwritable)?;
        }
    }
    let bytes = writer.into_inner().map_err(unwritable)?;
    let mut upload = blobs::create(&filed::name(reach, Kind::Csv), "text/csv")?;
    upload.write(&bytes)?;
    upload.finish()
}
