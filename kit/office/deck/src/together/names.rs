use std::collections::HashMap;

use deckcraft_engine::model::{MediaItem, Presentation};

use super::apart::foreign;
use super::ids::{Each, Kind};
use super::mark::Mark;

pub const NEW: u32 = 1_000_000_000;
const NOTES: u32 = 900_000_001;
const HANDOUT: u32 = 900_000_002;
const DEAD: u32 = u32::MAX;
const EVERY: usize = 61;
const EDGE: usize = 4096;

pub fn seal(item: &MediaItem) -> u32 {
    let mut mark = Mark::default();
    let data = item.data.as_slice();
    mark.bytes(&(data.len() as u64).to_le_bytes());
    mark.bytes(&data[..data.len().min(EDGE)]);
    mark.bytes(&data[data.len().saturating_sub(EDGE)..]);
    data.iter()
        .step_by(EVERY)
        .for_each(|byte| mark.bytes(&[*byte]));
    mark.bytes(item.link.as_deref().unwrap_or_default().as_bytes());
    let whole = mark.done();
    u32::try_from((whole ^ (whole >> 32)) & u64::from(u32::MAX)).unwrap_or(0)
}

fn listed(document: &Presentation) -> [Vec<u32>; 3] {
    let masters = &document.masters;
    let layouts = masters.iter().flat_map(|master| &master.layouts);
    [
        document.slides.iter().map(|slide| slide.id.0).collect(),
        layouts.map(|layout| layout.id.0).collect(),
        masters.iter().map(|master| master.id.0).collect(),
    ]
}

const KINDS: [Kind; 3] = [Kind::Slide, Kind::Layout, Kind::Master];

fn numbered(list: &[u32], from: u32) -> impl Iterator<Item = (u32, u32)> {
    let count = move |at| from.saturating_add(u32::try_from(at).unwrap_or(0));
    list.iter()
        .enumerate()
        .map(move |(at, id)| (*id, count(at)))
}

fn standing(document: &Presentation) -> Vec<(Kind, u32, u32)> {
    let mut out = Vec::new();
    for (kind, list) in KINDS.iter().zip(listed(document)) {
        out.extend(numbered(&list, 0).map(|(id, name)| (*kind, id, name)));
    }
    let extra = [
        (&document.notes_master, NOTES),
        (&document.handout_master, HANDOUT),
    ];
    for (held, name) in extra {
        out.extend(held.iter().map(|one| (Kind::Master, one.id.0, name)));
    }
    out
}

#[derive(Default)]
struct Seals(HashMap<u32, u32>);

impl Seals {
    fn of(&mut self, document: &Presentation, id: u32) -> u32 {
        *self.0.entry(id).or_insert_with(|| {
            let item = document.media.iter().find(|item| item.id.0 == id);
            item.map_or(DEAD, seal)
        })
    }
}

pub struct Names<'a> {
    document: &'a Presentation,
    names: HashMap<(Kind, u32), u32>,
    seals: Seals,
}

impl<'a> Names<'a> {
    pub fn of(old: &'a Presentation) -> Self {
        let names = standing(old);
        let names = names.into_iter().map(|(kind, id, name)| ((kind, id), name));
        Self {
            document: old,
            names: names.collect(),
            seals: Seals::default(),
        }
    }

    pub fn beside(old: &Presentation, new: &'a Presentation) -> Self {
        let mut out = Names::of(old).names;
        for (kind, list) in KINDS.iter().zip(listed(new)) {
            let added: Vec<u32> = list
                .into_iter()
                .filter(|id| !out.contains_key(&(*kind, *id)))
                .collect();
            out.extend(numbered(&added, NEW).map(|(id, name)| ((*kind, id), name)));
        }
        for (kind, id, name) in standing(new) {
            if name == NOTES || name == HANDOUT {
                out.insert((kind, id), name);
            }
        }
        Self {
            document: new,
            names: out,
            seals: Seals::default(),
        }
    }

    pub fn name(&mut self, kind: Kind, id: u32) -> u32 {
        match kind {
            Kind::Shape => id,
            Kind::Media => self.seals.of(self.document, id),
            _ => self.names.get(&(kind, id)).copied().unwrap_or(DEAD),
        }
    }

    pub fn give(&mut self) -> Box<Each<'_>> {
        Box::new(|kind, id| *id = self.name(kind, *id))
    }
}

pub struct Ids {
    ids: HashMap<(Kind, u32), u32>,
    pub missing: bool,
}

impl Ids {
    pub fn of(old: &Presentation) -> Self {
        let ids = standing(old);
        Self {
            ids: ids
                .into_iter()
                .map(|(kind, id, name)| ((kind, name), id))
                .collect(),
            missing: false,
        }
    }

    pub fn know(&mut self, media: &[MediaItem]) {
        for item in media {
            self.ids
                .entry((Kind::Media, seal(item)))
                .or_insert(item.id.0);
        }
    }

    fn id(&mut self, kind: Kind, name: u32) -> u32 {
        if kind == Kind::Shape || name == DEAD {
            return name;
        }
        if let Some(id) = self.ids.get(&(kind, name)) {
            return *id;
        }
        if kind == Kind::Media {
            self.missing = true;
            return DEAD;
        }
        let id = foreign();
        self.ids.insert((kind, name), id);
        id
    }

    pub fn give(&mut self) -> Box<Each<'_>> {
        Box::new(|kind, name| *name = self.id(kind, *name))
    }
}
