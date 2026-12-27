use crate::content::ContentOrder;
use crate::desk::Desk;
use crate::orders::Reach;
use crate::spread::together;
use crate::steps::What;
use pdfcraft_engine::Edit;
use pdfcraft_render::text::find_in_text;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::ops::Range;

const EDGE: f64 = 1.0;
const STEPS: usize = 16;

#[derive(Clone, Deserialize, PartialEq)]
struct Only {
    page: usize,
    spots: Vec<[f64; 2]>,
    nth: usize,
}

#[derive(Clone, Default)]
struct Found {
    edits: Vec<Edit>,
    count: usize,
}

#[derive(Default)]
pub(crate) struct Gathered {
    stamp: u64,
    wanted: Option<Wanted>,
    pages: BTreeMap<usize, Found>,
}

#[derive(Clone, Deserialize, PartialEq)]
struct Wanted {
    find: String,
    with: String,
    #[serde(default)]
    exact: bool,
    #[serde(default)]
    whole: bool,
    only: Option<Only>,
}

#[derive(Deserialize)]
struct Piece {
    block: usize,
    text: String,
    #[serde(rename = "box")]
    area: [f64; 4],
    unseen: bool,
}

impl Piece {
    fn holds(&self, [x, y]: [f64; 2]) -> bool {
        let [left, top, wide, high] = self.area;
        let is_beside = x >= left - EDGE && x <= left + wide + EDGE;
        is_beside && y >= top - EDGE && y <= top + high + EDGE
    }
}

impl Wanted {
    fn read(told: Value) -> Result<Self, String> {
        let wanted: Self = serde_json::from_value(told).map_err(|error| error.to_string())?;
        match wanted.find.trim().is_empty() {
            true => Err("nothing: there is nothing to find".into()),
            false => Ok(wanted),
        }
    }

    fn places(&self, text: &str) -> Vec<Range<usize>> {
        find_in_text(text, &self.find, self.exact, self.whole, usize::MAX)
    }

    fn chosen(&self, pieces: &[Piece]) -> Vec<(usize, Vec<Range<usize>>)> {
        let found = pieces.iter().map(|piece| self.places(&piece.text));
        let found = found.enumerate().filter(|(_, places)| !places.is_empty());
        let Some(only) = &self.only else {
            return found.collect();
        };
        let Some(spot) = only.spots.get(only.nth) else {
            return Vec::new();
        };
        let size = |at: &usize| pieces.get(*at).map_or(0.0, |own| own.area[2] * own.area[3]);
        let near = found.filter(|(at, _)| pieces.get(*at).is_some_and(|own| own.holds(*spot)));
        let one = near.min_by(|(a, _), (b, _)| size(a).total_cmp(&size(b)));
        let one = one.and_then(|(at, places)| {
            let own = pieces.get(at)?;
            let before = only.spots.iter().take(only.nth);
            let nth = before.filter(|spot| own.holds(**spot)).count();
            Some((at, vec![places.get(nth)?.clone()]))
        });
        one.into_iter().collect()
    }

    fn spaced(&self, text: &str, place: &Range<usize>) -> Range<usize> {
        let is_gap = |sign: Option<char>| sign == Some(' ');
        let before = text.get(..place.start).unwrap_or_default();
        let after = text.get(place.end..).unwrap_or_default();
        let is_ahead = is_gap(before.chars().next_back());
        let is_behind = is_gap(after.chars().next());
        let is_gone = self.with.is_empty() && is_behind && (is_ahead || before.is_empty());
        let start = self.find.starts_with(' ') && is_ahead;
        let end = (self.find.ends_with(' ') && is_behind) || (is_gone && !start);
        place.start - usize::from(start)..place.end + usize::from(end)
    }

    fn written(&self, text: &str, places: &[Range<usize>]) -> String {
        let mut out = String::new();
        let mut from = 0;
        for place in places.iter().map(|place| self.spaced(text, place)) {
            out.push_str(text.get(from..place.start).unwrap_or_default());
            out.push_str(&self.with);
            from = place.end.max(from);
        }
        out.push_str(text.get(from..).unwrap_or_default());
        out
    }
}

impl Desk {
    fn pieces(&self, page: usize) -> Result<Vec<Piece>, String> {
        let blocks = self.content(page)?["blocks"].take();
        serde_json::from_value(blocks).map_err(|error| error.to_string())
    }

    fn gathered(&mut self, wanted: &Wanted) -> Result<BTreeMap<usize, Found>, String> {
        let stamp = self.stamp()?;
        let held = std::mem::take(&mut self.gathered);
        let is_same = held.stamp == stamp && held.wanted.as_ref() == Some(wanted);
        Ok(if is_same { held.pages } else { BTreeMap::new() })
    }

    pub(crate) fn gather(&mut self, page: usize, asked: Value) -> Result<Value, String> {
        let wanted = Wanted::read(asked)?;
        let mut pages = self.gathered(&wanted)?;
        let found = self.replace_on(page, &wanted)?;
        let count = found.count;
        pages.insert(page, found);
        self.gathered = Gathered {
            stamp: self.stamp()?,
            wanted: Some(wanted),
            pages,
        };
        Ok(json!(count))
    }

    pub(crate) fn replace(&mut self, told: Value) -> Result<Value, String> {
        let wanted = Wanted::read(told.clone())?;
        let before = self.stamp()?;
        let pages = match &wanted.only {
            Some(only) => only.page..only.page + 1,
            None => 0..self.document()?.info.pages.len(),
        };
        let mut ready = self.gathered(&wanted)?;
        let mut edits = Vec::new();
        let mut count = 0;
        for page in pages {
            let found = match ready.remove(&page) {
                Some(found) => found,
                None => self.replace_on(page, &wanted)?,
            };
            count += found.count;
            edits.extend(found.edits);
        }
        if !edits.is_empty() {
            self.apply(together(edits))?;
        }
        self.noted(What::Order(told, None), None, before)?;
        let reach = match wanted.only {
            Some(only) => Reach::page(only.page),
            None => Reach::Every,
        };
        let mut done = self.settled(before, reach)?;
        done["replaced"] = json!(count);
        Ok(done)
    }

    fn replace_on(&mut self, page: usize, wanted: &Wanted) -> Result<Found, String> {
        let pieces = self.pieces(page)?;
        let mut count = 0;
        let mut own = Vec::new();
        let mut steps = 0;
        for (at, places) in wanted.chosen(&pieces).into_iter().rev() {
            let Some(old) = pieces.get(at).filter(|old| !old.unseen) else {
                continue;
            };
            let now = self.pieces(page)?;
            let same = now.get(at).filter(|now| now.text == old.text);
            let Some(block) = same.map(|now| now.block) else {
                continue;
            };
            let text = wanted.written(&old.text, &places);
            if text == old.text {
                count += places.len();
            } else if let Some(edit) = self.exchanged(page, block, text)? {
                count += places.len();
                own.push(edit);
                steps += 1;
            }
            if steps == STEPS {
                self.taken_back(steps)?;
                self.apply(together(own.clone()))?;
                steps = 1;
            }
        }
        self.taken_back(steps)?;
        Ok(Found { edits: own, count })
    }

    fn exchanged(
        &mut self,
        page: usize,
        block: usize,
        text: String,
    ) -> Result<Option<Edit>, String> {
        let before = self.stamp()?;
        let order = ContentOrder::Text {
            page,
            block,
            text,
            letters: Default::default(),
        };
        let edit = order.edit(self, None)?;
        self.remember_starts(page)?;
        self.last = None;
        if self.stretched(edit).is_err() || self.stamp()? == before {
            return Ok(None);
        }
        Ok(self.last.clone())
    }

    fn taken_back(&mut self, steps: usize) -> Result<(), String> {
        (0..steps).try_for_each(|_| self.back())
    }
}
