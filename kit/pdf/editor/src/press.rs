use crate::bleed::{LEAST, with_bleed};
use crate::desk::Desk;
use crate::screen::{TINY, on_paper};
use crate::standins::with_stand_ins;
use pdfcraft_engine::printcheck::{DrawnImage, PageBoxes};
use pdfcraft_engine::{ColourTarget, ConvertColours, Document, Edit, Hairlines};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const COARSE: f64 = 150.0;
const SOFT: f64 = 300.0;
const MOST: usize = 100;
const QUIET: [&str; 3] = ["Link", "Widget", "Popup"];
const NAMED: usize = 12;
const ALIKE: f64 = 1.0;
const THIN: Hairlines = Hairlines {
    narrower_than: 0.2,
    width: 0.25,
    type3: false,
    patterns: false,
};

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum PressOrder {
    Grey,
    Thicken,
    Mix,
}

impl PressOrder {
    pub fn edit(self, desk: &Desk) -> Result<Edit, String> {
        let pages = (0..desk.document()?.info.pages.len()).collect();
        let settings = ConvertColours {
            target: ColourTarget::Gray,
            annotations: true,
            ..ConvertColours::default()
        };
        Ok(match self {
            Self::Mix => Edit::ConvertSpotsToProcess { inks: Vec::new() },
            Self::Grey => Edit::ConvertColours { pages, settings },
            Self::Thicken => Edit::FixHairlines {
                pages,
                settings: THIN,
            },
        })
    }
}

fn judged(rule: &str, wrong: &str, mut pages: Vec<u32>) -> Value {
    pages.sort_unstable();
    pages.dedup();
    let status = if pages.is_empty() { "passed" } else { wrong };
    let places: Vec<Value> = pages
        .iter()
        .take(MOST)
        .map(|page| json!({ "page": page.saturating_sub(1), "box": null }))
        .collect();
    json!({ "rule": rule, "status": status, "count": pages.len(), "places": places })
}

fn unlike(pages: &[PageBoxes]) -> Vec<u32> {
    let size = |page: &PageBoxes| {
        let [a, b] = page.trim_mm;
        [a.min(b), a.max(b)]
    };
    let Some(first) = pages.first().map(size) else {
        return Vec::new();
    };
    let is_other = |page: &&PageBoxes| {
        let own = size(page);
        (own[0] - first[0]).abs() > ALIKE || (own[1] - first[1]).abs() > ALIKE
    };
    pages
        .iter()
        .filter(is_other)
        .map(|page| page.page)
        .collect()
}

fn coarseness(images: &[DrawnImage]) -> BTreeMap<u32, f64> {
    let mut worst = BTreeMap::new();
    for image in images {
        let held = worst.entry(image.page).or_insert(image.ppi);
        *held = held.min(image.ppi);
    }
    worst
}

fn stated(rule: &str, status: &str) -> Value {
    json!({ "rule": rule, "status": status, "count": 0, "places": [] })
}

impl Desk {
    fn thin(&self) -> Vec<u32> {
        let pages = self.document().map_or(0, |held| held.info.pages.len());
        let mut found = Vec::new();
        self.thin_among(&(0..pages).collect::<Vec<_>>(), &mut found);
        found
    }

    fn thin_among(&self, pages: &[usize], found: &mut Vec<u32>) {
        let is_known = pages.is_empty() || found.len() > NAMED;
        if is_known || self.session.count_hairlines(self.doc, pages, &THIN).lines == 0 {
            return;
        }
        if let [page] = pages {
            found.extend(u32::try_from(page + 1).ok());
            return;
        }
        let (first, second) = pages.split_at(pages.len() / 2);
        self.thin_among(first, found);
        self.thin_among(second, found);
    }

    fn tiny(document: &Document, small: &[u32]) -> Vec<u32> {
        let is_tiny = |page: &&u32| {
            let blocks = document.text_blocks(page.saturating_sub(1) as usize);
            let mut seen = blocks.iter().filter(|held| !held.invisible);
            seen.any(|held| held.size < TINY && !held.text.trim().is_empty())
        };
        let pages = small.iter().filter(is_tiny);
        pages.take(NAMED + 1).copied().collect()
    }

    fn looks(&self) -> Result<[Value; 5], String> {
        let document = self.document()?;
        let notes = document.info.annotations.iter();
        let notes = notes.filter(|note| !QUIET.contains(&note.subtype.as_str()));
        let noted = notes.filter_map(|note| u32::try_from(note.page + 1).ok());
        let locked = if document.info.encrypted {
            "failed"
        } else {
            "passed"
        };
        let told = on_paper(document.display.clone(), self.password.as_deref());
        let [screen, heavy, tiny] = match told {
            Some(told) => [
                judged("screen", "manual", told.screen),
                judged("heavy", "manual", told.heavy),
                judged("tiny", "manual", Self::tiny(document, &told.small)),
            ],
            None => ["screen", "heavy", "tiny"].map(|rule| stated(rule, "manual")),
        };
        let noted = judged("notes", "manual", noted.collect());
        Ok([stated("locked", locked), screen, heavy, tiny, noted])
    }

    fn mixing(&self, has_spots: bool) -> (bool, bool) {
        if !has_spots {
            return (false, false);
        }
        self.session
            .count_spots_to_process(self.doc, &[])
            .map_or((true, false), |told| {
                let mixable = told.converted() > 0;
                (mixable || !told.refused.is_empty(), mixable)
            })
    }

    pub(crate) fn for_press(&mut self, bleed: bool) -> Result<Vec<u8>, String> {
        let bytes = self.save().map(with_stand_ins)?;
        let copy = self.aside(bytes.clone())?;
        let made = self.session.get(copy);
        let left = made.map(|made| made.print_readiness().fonts_not_embedded);
        self.session.close(copy);
        match left {
            Some(left) if left.is_empty() && bleed => with_bleed(bytes),
            Some(left) if left.is_empty() => Ok(bytes),
            Some(left) => Err(format!("unembedded: {}", left.join(", "))),
            None => Err("no file is open".into()),
        }
    }

    pub(crate) fn press(&self) -> Result<Value, String> {
        let document = self.document()?;
        let told = document.print_readiness();
        if told.pages.is_empty() {
            return Err("read_only: the file cannot be checked".into());
        }
        let worst = coarseness(&told.images);
        let between = |low: f64, high: f64| -> Vec<u32> {
            let is_in = |ppi: f64| ppi >= low && ppi < high;
            let held = worst.iter().filter(|(_, ppi)| is_in(**ppi));
            held.map(|(page, _)| *page).collect()
        };
        let margin = |sides: [f64; 4]| sides.into_iter().fold(f64::INFINITY, f64::min);
        let trimmed = told.pages.iter().filter(|page| page.trim_set);
        let tight = trimmed.filter(|page| margin(page.bleed_margin_mm) < LEAST);
        let untrimmed = told.pages.iter().filter(|page| !page.trim_set);
        let mut fonts = told.fonts_not_embedded.clone();
        fonts.sort();
        fonts.dedup();
        let inks = document.inks().map(|list| list.inks).unwrap_or_default();
        let mut spots: Vec<_> = inks.iter().filter(|ink| !ink.process).collect();
        let (used, mixable) = self.mixing(!spots.is_empty());
        spots.retain(|_| used);
        let on_pages = |page: &usize| u32::try_from(page + 1).unwrap_or(u32::MAX);
        let unread = !told.overprint.proven() && told.overprint.page.is_none();
        let rules = [
            stated("fonts", if fonts.is_empty() { "passed" } else { "failed" }),
            judged("coarse", "failed", between(0.0, COARSE)),
            judged("soft", "manual", between(COARSE, SOFT)),
            judged("bleed", "failed", tight.map(|page| page.page).collect()),
            judged("trim", "manual", untrimmed.map(|page| page.page).collect()),
            judged("thin", "failed", self.thin()),
            judged("sizes", "manual", unlike(&told.pages)),
            if unread {
                stated("overprint", "manual")
            } else {
                judged(
                    "overprint",
                    "manual",
                    told.overprint.page.into_iter().collect(),
                )
            },
            judged(
                "spots",
                "manual",
                spots
                    .iter()
                    .flat_map(|ink| ink.pages.iter().map(on_pages))
                    .collect(),
            ),
        ];
        let coarsest = worst.values().copied().reduce(f64::min);
        Ok(json!({
            "rules": rules.into_iter().chain(self.looks()?).collect::<Vec<_>>(),
            "fonts": fonts,
            "spots": spots.iter().take(MOST).map(|ink| &ink.name).collect::<Vec<_>>(),
            "mixable": mixable,
            "coarsest": coarsest.map(f64::round),
            "unmeasured": told.resolution_unknown,
        }))
    }
}
