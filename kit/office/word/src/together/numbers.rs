use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use office_bridge::read;
use serde_json::{Map, Value, json};
use wordcraft_engine::doc::{Block, Blocks, Document, Revision};

use super::steps::text;

type Moved = BTreeMap<u32, u32>;

pub struct Numbers {
    base: Document,
    revisions: Option<(u32, u32)>,
    noted: Vec<Revision>,
    parts: Moved,
    comments: Moved,
    nums: Moved,
    abstracts: Moved,
}

const REVISED: &[&str] = &["ins", "del", "rev"];

fn moved(base: &[u32], theirs: &[u32], mine: &[u32]) -> Moved {
    let mut free = theirs.iter().chain(mine).max().copied().unwrap_or(0);
    let both = mine
        .iter()
        .filter(|id| !base.contains(id) && theirs.contains(id));
    both.map(|id| {
        free += 1;
        (*id, free)
    })
    .collect()
}

fn number(value: &Value) -> Option<u32> {
    value.as_u64().and_then(|number| u32::try_from(number).ok())
}

impl Numbers {
    pub fn of(base: &Document, theirs: &Document, mine: &Document) -> Option<Self> {
        let all = [base, theirs, mine];
        let of = |ids: fn(&Document) -> Vec<u32>| {
            let [base, theirs, mine] = all.map(ids);
            moved(&base, &theirs, &mine)
        };
        let [known, added, own] = all.map(|one| u32::try_from(one.revisions.len()).unwrap_or(0));
        let apart = theirs.revisions != mine.revisions;
        let numbers = Self {
            base: base.clone(),
            noted: theirs.revisions.clone(),
            revisions: (apart && added > known && own > known).then(|| (known, added - known)),
            parts: of(|one| one.parts.keys().copied().collect()),
            comments: of(|one| one.comments.keys().copied().collect()),
            nums: of(|one| one.numbering.nums.iter().map(|num| num.id).collect()),
            abstracts: of(|one| one.numbering.abstracts.iter().map(|one| one.id).collect()),
        };
        (!numbers.is_empty()).then_some(numbers)
    }

    fn is_empty(&self) -> bool {
        let moved = [&self.parts, &self.comments, &self.nums, &self.abstracts];
        self.revisions.is_none() && moved.iter().all(|moved| moved.is_empty())
    }

    fn revision(&self, number: u32) -> Option<u32> {
        let (known, shift) = self.revisions?;
        (number >= known).then_some(number + shift)
    }

    fn of_field(&self, name: &str, holder: (Option<&str>, &str), number: u32) -> Option<u32> {
        let (kind, within) = holder;
        let moved = match (name, kind, within) {
            (name, ..) if REVISED.contains(&name) => return self.revision(number),
            ("id", Some("noteRef"), _) | ("story" | "part" | "next", ..) => &self.parts,
            ("default" | "first" | "even", _, "headers" | "footers") => &self.parts,
            ("id", Some("commentStart" | "commentEnd"), _) | ("parent", ..) => &self.comments,
            ("num", _, "numbering") | ("id", _, "nums") => &self.nums,
            ("abstractId", ..) | ("id", _, "abstracts") => &self.abstracts,
            _ => return None,
        };
        moved.get(&number).copied()
    }

    fn object(&self, map: &mut Map<String, Value>, within: &str) -> bool {
        let kind = map.get("type").and_then(Value::as_str).map(str::to_owned);
        let mut found = false;
        for (name, value) in map.iter_mut() {
            let holder = (kind.as_deref(), within);
            let new = number(value).and_then(|number| self.of_field(name, holder, number));
            if let Some(new) = new {
                *value = json!(new);
                found = true;
            } else {
                found |= self.walk(value, name);
            }
        }
        found
    }

    fn walk(&self, value: &mut Value, within: &str) -> bool {
        match value {
            Value::Array(list) => {
                let mut found = false;
                for one in list {
                    found |= self.walk(one, within);
                }
                found
            }
            Value::Object(map) => self.object(map, within),
            _ => false,
        }
    }

    fn block(&self, block: &Arc<Block>) -> Result<Arc<Block>, String> {
        let mut value = text(&**block)?;
        if !self.walk(&mut value, "") {
            return Ok(block.clone());
        }
        Ok(Arc::new(read(&value)?))
    }

    fn blocks(&self, old: &Blocks, blocks: &mut Blocks) -> Result<(), String> {
        let old: HashSet<_> = old.iter().map(Arc::as_ptr).collect();
        for block in blocks {
            if !old.contains(&Arc::as_ptr(block)) {
                *block = self.block(block)?;
            }
        }
        Ok(())
    }

    fn renamed<T: Clone>(moved: &Moved, held: &BTreeMap<u32, T>) -> BTreeMap<u32, T> {
        let new = |id: &u32| moved.get(id).copied().unwrap_or(*id);
        held.iter()
            .map(|(id, one)| (new(id), one.clone()))
            .collect()
    }

    pub fn moved(&self, document: &Document) -> Result<Document, String> {
        let base = &self.base;
        let mut out = document.clone();
        if self.revisions.is_some() && document.revisions.len() > base.revisions.len() {
            out.revisions = self.noted.clone();
            out.revisions
                .extend_from_slice(&document.revisions[base.revisions.len()..]);
        }
        self.blocks(&base.body, &mut out.body)?;
        let none = Blocks::default();
        for (id, part) in &mut out.parts {
            let old = base.parts.get(id).map_or(&none, |part| &part.blocks);
            self.blocks(old, &mut part.blocks)?;
            if let Some(next) = part.body.next.as_mut() {
                *next = self.parts.get(next).copied().unwrap_or(*next);
            }
        }
        out.parts = Self::renamed(&self.parts, &out.parts);
        let mut comments = text(&out.comments)?;
        self.walk(&mut comments, "");
        out.comments = Self::renamed(&self.comments, &read(&comments)?);
        let mut section = text(&out.last_section)?;
        if self.walk(&mut section, "") {
            out.last_section = read(&section)?;
        }
        let mut numbering = text(&*out.numbering)?;
        if self.walk(&mut numbering, "") {
            out.numbering = Arc::new(read(&numbering)?);
        }
        Ok(out)
    }
}
