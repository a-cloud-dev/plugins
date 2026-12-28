use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{
    Color, Sheet, Sparkline, SparklineEmpty, SparklineGroup, Theme, Workbook,
};
use office_bridge::Package;

use super::parts::{Added, KEPT, Told, changed, groups, sheets};
use crate::cropped::attribute;

pub(super) const POINTS: [&str; 5] = ["high", "low", "first", "last", "negative"];
const MARKERS: &str = "colorMarkers";
const AXIS: &str = "colorAxis";
const IN_ORDER: [&str; 7] = [
    "colorNegative",
    AXIS,
    MARKERS,
    "colorFirst",
    "colorLast",
    "colorHigh",
    "colorLow",
];
const POINT: &str = "rgb=\"FFD00000\"";
const LINE: &str = "rgb=\"FF000000\"";
const BITS: usize = POINTS.len();
const KEYS: usize = 1 << (32 - BITS);

#[derive(Default, Debug)]
struct Look {
    attributes: BTreeMap<String, String>,
    colors: BTreeMap<String, String>,
    dates: Option<String>,
}

#[derive(Default)]
pub(crate) struct Looks {
    kept: BTreeMap<usize, Look>,
}

fn usual(name: &str) -> &'static str {
    if name == AXIS { LINE } else { POINT }
}

fn colored(point: &str) -> String {
    let (first, rest) = point.split_at(1);
    format!("color{}{rest}", first.to_uppercase())
}

pub(super) fn key(text: &str) -> usize {
    let mixed = text.bytes().fold(0x811c_9dc5_u32, |mixed, byte| {
        (mixed ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    usize::try_from(mixed).unwrap_or_default() % KEYS
}

pub(super) fn is_on(line: &Sparkline, point: usize) -> bool {
    line.group.is_some_and(|group| group.id >> point & 1 == 1)
}

pub(super) fn grouped(line: Option<SparklineGroup>, key: usize, points: usize) -> SparklineGroup {
    let usual = SparklineGroup {
        id: 0,
        minimum: None,
        maximum: None,
        empty: Some(SparklineEmpty::Gap),
        display_hidden: None,
    };
    SparklineGroup {
        id: key << BITS | points,
        ..line.unwrap_or(usual)
    }
}

pub(super) fn split(group: SparklineGroup) -> (usize, usize) {
    (group.id >> BITS, group.id & ((1 << BITS) - 1))
}

pub(super) fn free(sheet: &Sheet, mut key: usize) -> usize {
    let groups = sheet.sparklines.iter().filter_map(|line| line.group);
    let taken: BTreeSet<usize> = groups.map(|group| split(group).0).collect();
    while taken.contains(&key) {
        key = (key + 1) % KEYS;
    }
    key
}

impl Look {
    fn of(told: &Told<'_>) -> Self {
        let attributes = KEPT.iter().filter_map(|name| {
            let value = told.attribute(name)?;
            Some(((*name).to_owned(), value.replace('"', "&quot;")))
        });
        let colors = IN_ORDER.iter().filter_map(|name| {
            let color = told.color(name)?;
            (color != usual(name)).then(|| ((*name).to_owned(), color))
        });
        Self {
            attributes: attributes.collect(),
            colors: colors.collect(),
            dates: told.dates(),
        }
    }

    fn is_empty(&self) -> bool {
        self.attributes.is_empty() && self.colors.is_empty() && self.dates.is_none()
    }

    fn added(&self, points: usize) -> Added {
        let on = POINTS.iter().enumerate();
        let on = on.filter(|(at, _)| points >> at & 1 == 1);
        let on: String = on.map(|(_, name)| format!(" {name}=\"1\"")).collect();
        let kept = self.attributes.iter();
        let kept: String = kept
            .map(|(name, value)| format!(" {name}=\"{value}\""))
            .collect();
        let colors = IN_ORDER.iter().map(|name| {
            let color = self.colors.get(*name).map_or(usual(name), String::as_str);
            format!("<{name} {color}/>")
        });
        Added {
            attributes: on + &kept,
            colors: colors.collect(),
            dates: self.dates.clone(),
        }
    }
}

fn read(attributes: &str) -> Option<Color> {
    let text = format!(" {attributes}");
    let value = |name: &str| attribute(&text, name).map(|(_, value)| value);
    if let Some(rgb) = value("rgb") {
        return Color::from_hex(rgb);
    }
    let theme = value("theme")?.parse().ok()?;
    let tint = value("tint").and_then(|tint| tint.parse::<f64>().ok());
    #[expect(clippy::cast_possible_truncation)]
    let tint = (tint.unwrap_or_default() * 1000.0).clamp(-1000.0, 1000.0) as i16;
    Some(Color::Theme(theme, tint))
}

fn placed(sheet: &Sheet, told: &Told<'_>) -> Vec<usize> {
    let cells: BTreeSet<CellRef> = told.cells().filter_map(CellRef::parse).collect();
    let lines = sheet.sparklines.iter().enumerate();
    let lines = lines.filter(|(_, line)| cells.contains(&line.cell));
    lines.map(|(at, _)| at).collect()
}

impl Looks {
    pub(crate) fn of(book: &mut Workbook, bytes: &[u8]) -> Self {
        let mut looks = Self::default();
        if book.sheets.iter().all(|sheet| sheet.sparklines.is_empty()) {
            return looks;
        }
        if let Some(mut package) = Package::open(bytes) {
            for (name, part) in sheets(&mut package).unwrap_or_default() {
                let mut sheets = book.sheets.iter_mut();
                let sheet = sheets.find(|sheet| sheet.name == name);
                let sheet = sheet.filter(|sheet| !sheet.sparklines.is_empty());
                let mut text = || String::from_utf8(package.read(&part)?).ok();
                if let Some((sheet, text)) = sheet.and_then(|sheet| Some((sheet, text()?))) {
                    looks.take(Arc::make_mut(sheet), &text);
                }
            }
        }
        looks
    }

    fn take(&mut self, sheet: &mut Sheet, text: &str) {
        let mut taken = BTreeSet::new();
        for (_, told) in groups(text) {
            let lines = placed(sheet, &told);
            let Some(first) = lines.first().and_then(|at| sheet.sparklines.get(*at)) else {
                continue;
            };
            let look = Look::of(&told);
            let on = POINTS.iter().enumerate();
            let on = on.filter(|(_, name)| told.is_on(name));
            let points = on.map(|(at, _)| 1 << at).sum::<usize>();
            if look.is_empty() && points == 0 && first.group.is_none() {
                continue;
            }
            let mut key = if look.is_empty() {
                super::own_key(sheet, first.cell, &first.source)
            } else {
                key(&format!("{look:?}"))
            };
            while !taken.insert(key) {
                key = (key + 1) % KEYS;
            }
            let group = grouped(first.group, key, points);
            for at in lines {
                if let Some(line) = sheet.sparklines.get_mut(at) {
                    line.group = Some(group);
                }
            }
            self.kept.insert(key, look);
        }
    }

    pub(crate) fn join(&mut self, other: Self) {
        self.kept.extend(other.kept);
    }

    fn look(&self, line: &Sparkline) -> Option<&Look> {
        self.kept.get(&split(line.group?).0)
    }

    pub(super) fn color(&self, line: &Sparkline, point: &str, theme: &Theme) -> [u8; 3] {
        let name = colored(point);
        let own = self.look(line).and_then(|look| look.colors.get(&name));
        let own = own.map_or(POINT, String::as_str);
        let color = read(own).or_else(|| read(POINT));
        let color = color.and_then(|color| color.resolve(theme));
        color.unwrap_or_default()
    }

    pub(crate) fn back_in(&self, saved: Vec<u8>, book: &Workbook) -> Vec<u8> {
        let mut added = BTreeMap::new();
        for sheet in book
            .sheets
            .iter()
            .filter(|sheet| !sheet.sparklines.is_empty())
        {
            let mut seen = BTreeSet::new();
            let lines = sheet.sparklines.iter();
            let firsts = lines.filter(|line| line.group.is_none_or(|group| seen.insert(group.id)));
            let plain = Look::default();
            let all = firsts.map(|line| {
                let points = line.group.map_or(0, |group| split(group).1);
                self.look(line).unwrap_or(&plain).added(points)
            });
            added.insert(sheet.name.clone(), all.collect());
        }
        if added.is_empty() {
            return saved;
        }
        changed(&saved, &added).unwrap_or(saved)
    }
}
