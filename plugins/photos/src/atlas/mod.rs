use std::sync::LazyLock;

use acloud::prelude::*;

use crate::roaming::on_plane;

const DATA: &[u8] = include_bytes!("places.bin");
const RECORD: usize = 12;
const FARTHEST_KM: f64 = 40.0;
const KM_PER_DEGREE: f64 = 111.2;
const MOST_TOWNS: usize = 40;
const TOWN_WIDTH: f64 = 130.0;
const TOWN_HEIGHT: f64 = 44.0;

static ATLAS: LazyLock<Atlas> = LazyLock::new(Atlas::open);

struct Atlas {
    areas: Vec<[&'static str; 4]>,
    table: &'static [u8],
    texts: &'static [u8],
}

#[derive(Debug, Default, PartialEq)]
pub struct Spot {
    pub english: String,
    pub german: String,
    pub local: String,
}

fn whole(bytes: &[u8], at: usize) -> usize {
    let found = bytes
        .get(at..at + 4)
        .and_then(|part| <[u8; 4]>::try_from(part).ok());
    found.map_or(0, |part| u32::from_le_bytes(part) as usize)
}

fn half(bytes: &[u8], at: usize) -> i16 {
    let found = bytes
        .get(at..at + 2)
        .and_then(|part| <[u8; 2]>::try_from(part).ok());
    found.map_or(0, i16::from_le_bytes)
}

impl Atlas {
    fn open() -> Self {
        let (count, length) = (whole(DATA, 0), whole(DATA, 4));
        let (areas, rest) = DATA[8..].split_at(length);
        let (table, texts) = rest.split_at(count * RECORD);
        let areas = str::from_utf8(areas).unwrap_or_default().split('\n');
        Self {
            areas: areas.map(fields).collect(),
            table,
            texts,
        }
    }

    fn spot(&self, record: &[u8]) -> Spot {
        let text = &self.texts[whole(record, 8).min(self.texts.len())..];
        let line = text.split(|byte| *byte == b'\n').next().unwrap_or_default();
        let [english, german, local, _] = fields(str::from_utf8(line).unwrap_or_default());
        let german = if german.is_empty() { english } else { german };
        let area = usize::from(half(record, 4).cast_unsigned());
        let [region, bezirk, country, land] = self.areas.get(area).copied().unwrap_or_default();
        Spot {
            english: joined([english, region, country]),
            german: joined([german, bezirk, land]),
            local: local.to_owned(),
        }
    }
}

fn fields(line: &'static str) -> [&'static str; 4] {
    let mut parts = line.split('\t');
    std::array::from_fn(|_| parts.next().unwrap_or_default())
}

fn joined(names: [&str; 3]) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for name in names {
        if !name.is_empty() && !kept.contains(&name) {
            kept.push(name);
        }
    }
    kept.join(", ")
}

fn between(one: f64, other: f64) -> f64 {
    let way = (one - other).abs();
    way.min(360.0 - way)
}

pub fn near(latitude: f64, longitude: f64) -> Option<Spot> {
    let narrowing = latitude.to_radians().cos();
    let mut best: Option<(f64, &[u8])> = None;
    for record in ATLAS.table.as_chunks::<RECORD>().0 {
        let north = f64::from(half(record, 0)) / 360.0 - latitude;
        if north.abs() * KM_PER_DEGREE > FARTHEST_KM {
            continue;
        }
        let east = between(f64::from(half(record, 2)) / 180.0, longitude) * narrowing;
        let away = north.hypot(east) * KM_PER_DEGREE;
        let edge = away - f64::from(record[6]) / 5.0;
        if away <= FARTHEST_KM && best.is_none_or(|(least, _)| edge < least) {
            best = Some((edge, record));
        }
    }
    best.map(|(_, record)| ATLAS.spot(record))
}

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Town {
    pub english: String,
    pub german: String,
    pub latitude: f64,
    pub longitude: f64,
    pub size: i32,
}

fn alone(name: &str) -> String {
    name.split(',').next().unwrap_or_default().to_owned()
}

pub fn towns([south, west, north, east]: [f64; 4], world: f64) -> Vec<Town> {
    let table = ATLAS.table.as_chunks::<RECORD>().0.iter();
    let mut inside: Vec<(u8, f64, f64, &[u8; RECORD])> = table
        .filter_map(|record| {
            let latitude = f64::from(half(record, 0)) / 360.0;
            let longitude = f64::from(half(record, 2)) / 180.0;
            let is_inside =
                (south..=north).contains(&latitude) && (west..=east).contains(&longitude);
            is_inside.then_some((record[6], latitude, longitude, record))
        })
        .collect();
    inside.sort_by_key(|town| std::cmp::Reverse(town.0));
    let mut kept: Vec<(f64, f64, Town)> = Vec::new();
    for (size, latitude, longitude, record) in inside {
        if kept.len() == MOST_TOWNS {
            break;
        }
        let (across, down) = on_plane(latitude, longitude);
        let is_free = kept.iter().all(|(left, top, _)| {
            (left - across).abs() * world > TOWN_WIDTH || (top - down).abs() * world > TOWN_HEIGHT
        });
        if is_free {
            let spot = ATLAS.spot(record);
            let town = Town {
                english: alone(&spot.english),
                german: alone(&spot.german),
                latitude,
                longitude,
                size: i32::from(size),
            };
            kept.push((across, down, town));
        }
    }
    kept.into_iter().map(|(_, _, town)| town).collect()
}

#[cfg(test)]
mod tests {
    use super::{between, near, towns};

    #[test]
    fn a_place_is_known_by_its_name_in_both_languages() {
        let spot = near(48.137, 11.575).unwrap_or_default();
        assert_eq!(spot.english, "Munich, Bavaria, Germany");
        assert_eq!(spot.german, "München, Bayern, Deutschland");

        let spot = near(43.769, 11.256).unwrap_or_default();
        assert_eq!(spot.german, "Florenz, Toskana, Italien");
    }

    #[test]
    fn the_edge_of_a_large_town_is_still_that_town() {
        let spot = near(52.434, 13.26).unwrap_or_default();
        assert!(spot.german.starts_with("Berlin"), "{spot:?}");
    }

    #[test]
    fn the_line_where_the_days_meet_is_no_wall() {
        assert!((between(179.75, -179.75) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn the_largest_towns_come_first_and_none_covers_another() {
        let europe = towns([47.0, 5.0, 55.0, 15.0], 256.0 * 64.0);
        assert!(europe.iter().any(|town| town.german == "Berlin"));
        assert!(europe.iter().any(|town| town.german == "München"));
        assert!(europe.windows(2).all(|pair| pair[0].size >= pair[1].size));
        let close = towns([48.0, 11.4, 48.2, 11.7], 256.0 * 256.0);
        assert_eq!(close.len(), 1);
        assert_eq!(close[0].english, "Munich");
        assert!(towns([30.0, -41.0, 31.0, -40.0], 256.0).is_empty());
    }

    #[test]
    fn far_out_at_sea_there_is_no_place() {
        assert_eq!(near(30.0, -40.0), None);
    }
}
