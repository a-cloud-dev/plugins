use rqrr::{Grid, SimpleGrid};

use super::Picture;
use super::eyes::{Calm, Eye, Seen};

const SIZES: std::ops::RangeInclusive<usize> = 21..=41;
const LEAST: f64 = 10.0;
const CROOKED: f64 = 0.12;
const UNLIKE: f64 = 1.4;
const MIDDLE: f64 = 3.5;
const SHARPER: [f64; 4] = [0.0, 0.5, 1.0, 1.6];
const MOST: usize = 4;
const LETTERS: std::ops::RangeInclusive<usize> = 1..=10;
const DIGITS: std::ops::RangeInclusive<usize> = 1..=9;

struct Corners {
    corner: (f64, f64),
    along: (f64, f64),
    down: (f64, f64),
    modules: f64,
}

impl Corners {
    fn of([corner, right, below]: [&Eye; 3]) -> Option<Self> {
        let to = |eye: &Eye| (eye.at.0 - corner.at.0, eye.at.1 - corner.at.1);
        let (along, down) = (to(right), to(below));
        let (wide, high) = (along.0.hypot(along.1), down.0.hypot(down.1));
        let lean = (along.0 * down.0 + along.1 * down.1).abs() / (wide * high);
        let is_right = along.0 * down.1 > along.1 * down.0;
        let is_alike = [right, below]
            .iter()
            .all(|eye| eye.size < corner.size * UNLIKE && corner.size < eye.size * UNLIKE);
        let is_square =
            wide > corner.size * LEAST && (wide - high).abs() < wide * CROOKED && lean < CROOKED;
        let mean = (corner.size + right.size + below.size) / 3.0;
        (is_square && is_right && is_alike).then_some(Self {
            corner: corner.at,
            along,
            down,
            modules: (wide + high) / 2.0 / mean + 2.0 * MIDDLE,
        })
    }

    fn sizes(&self) -> [usize; 2] {
        let mut all: Vec<usize> = SIZES.step_by(4).collect();
        all.sort_by_key(|size| ((*size as f64 - self.modules).abs() * 100.0) as usize);
        [all[0], all[1]]
    }

    fn light(&self, calm: &Calm, size: usize) -> Option<Vec<f64>> {
        let span = size as f64 - 2.0 * MIDDLE;
        let spot = |at: usize| {
            let across = ((at % size) as f64 + 0.5 - MIDDLE) / span;
            let below = ((at / size) as f64 + 0.5 - MIDDLE) / span;
            let along = |corner: f64, along: f64, down: f64| corner + along * across + down * below;
            calm.at((
                along(self.corner.0, self.along.0, self.down.0),
                along(self.corner.1, self.along.1, self.down.1),
            ))
        };
        (0..size * size).map(spot).collect()
    }

    fn text(&self, calm: &Calm) -> Option<String> {
        self.sizes().into_iter().find_map(|size| {
            let light = self.light(calm, size)?;
            SHARPER
                .iter()
                .find_map(|share| decoded(&sharper(&light, size, *share), size))
        })
    }
}

fn sharper(light: &[f64], size: usize, share: f64) -> Vec<f64> {
    let one = |at: usize| {
        let (x, y) = (at % size, at / size);
        let near = [
            (x > 0).then(|| at - 1),
            (x + 1 < size).then_some(at + 1),
            (y > 0).then(|| at - size),
            (y + 1 < size).then_some(at + size),
        ];
        let near = near.map(|near| light[near.unwrap_or(at)]);
        light[at] + (light[at] - near.iter().sum::<f64>() / 4.0) * share
    };
    (0..size * size).map(one).collect()
}

fn decoded(light: &[f64], size: usize) -> Option<String> {
    let limit = |x: usize, y: usize| {
        let mean = |spots: [(usize, usize); 4]| {
            let light = spots.map(|(over, down)| light[(y + down) * size + x + over]);
            light.iter().sum::<f64>() / 4.0
        };
        let dark = mean([(3, 3), (2, 3), (4, 3), (3, 2)]);
        (dark + mean([(1, 1), (5, 1), (1, 5), (5, 5)])) / 2.0
    };
    let limit = (limit(0, 0) + limit(size - 7, 0) + limit(0, size - 7)) / 3.0;
    let grid = SimpleGrid::from_func(size, |x, y| light[y * size + x] < limit);
    Grid::new(grid).decode().ok().map(|(_, text)| text)
}

fn is_label(text: &str) -> bool {
    let letters = text.bytes().take_while(u8::is_ascii_alphabetic).count();
    let digits = &text[letters..];
    LETTERS.contains(&letters)
        && DIGITS.contains(&digits.len())
        && digits.bytes().all(|one| one.is_ascii_digit())
}

#[must_use]
pub fn labels(picture: &Picture) -> Vec<String> {
    let seen = Seen::of(picture);
    let eyes = seen.eyes();
    let mut found: Vec<String> = Vec::new();
    for at in 0..eyes.len().pow(3) {
        let many = eyes.len();
        let three = [at % many, at / many % many, at / many / many].map(|at| &eyes[at]);
        let text = Corners::of(three).and_then(|corners| corners.text(&seen.calm));
        let text = text.map(|text| text.trim().to_uppercase());
        found.extend(text.filter(|text| is_label(text) && !found.contains(text)));
        if found.len() == MOST {
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::Document;

    fn read(pdf: &[u8]) -> Vec<String> {
        let picture = Document::open(pdf.to_vec()).and_then(|pdf| pdf.picture(0));
        match picture {
            Ok(picture) => labels(&picture),
            Err(trouble) => panic!("{trouble:?}"),
        }
    }

    #[test]
    fn a_small_label_is_read_from_a_poor_scan() {
        let crooked = include_bytes!("../../../tests/sheets/labelled.pdf");
        assert_eq!(read(crooked), ["ASN00012"]);
        let lying = include_bytes!("../../../tests/sheets/labelled-text.pdf");
        assert_eq!(read(lying), ["ASN00305"]);
    }

    #[test]
    fn a_page_without_a_label_and_codes_of_others_say_nothing() {
        assert!(read(include_bytes!("../../../tests/sheets/colour.pdf")).is_empty());
        let blank = Picture::new(vec![255; 400 * 400], 400, 400);
        assert_eq!(blank.map(|blank| labels(&blank)), Some(Vec::new()));
        for text in [
            "https://a.example",
            "12",
            "ASN",
            "ASN 12",
            "BCD1x",
            "ASN1234567890",
            "",
        ] {
            assert!(!is_label(text), "{text}");
        }
        assert!(is_label("ASN00012") && is_label("A1"));
    }
}
