use std::sync::LazyLock;

const DATA: &[u8] = include_bytes!("places.bin");
const RECORD: usize = 12;
const FARTHEST_KM: f64 = 40.0;
const KM_PER_DEGREE: f64 = 111.2;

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

#[cfg(test)]
mod tests {
    use super::{between, near};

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
    fn far_out_at_sea_there_is_no_place() {
        assert_eq!(near(30.0, -40.0), None);
    }
}
