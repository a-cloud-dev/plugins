use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use deckcraft_engine::media_refs::presentation_media;
use deckcraft_engine::model::{Master, MediaId, MediaItem, Presentation, Slide};
use office_bridge::read;
use office_bridge::together::tree;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};

use super::apart::foreign;
use super::ids::{self, Each, Kind, head_of, with_head};
use super::names::{Ids, Names, seal};
use super::texts::{folded, unfolded};

type Doc = Arc<Presentation>;

trait Part: Clone + PartialEq + Serialize + DeserializeOwned {
    fn id(&self) -> u32;
    fn each(&mut self, each: &mut Each);
}

impl Part for Slide {
    fn id(&self) -> u32 {
        self.id.0
    }
    fn each(&mut self, each: &mut Each) {
        ids::slide(self, each);
    }
}

impl Part for Master {
    fn id(&self) -> u32 {
        self.id.0
    }
    fn each(&mut self, each: &mut Each) {
        ids::master(self, each);
    }
}

impl Part for Presentation {
    fn id(&self) -> u32 {
        0
    }
    fn each(&mut self, each: &mut Each) {
        ids::head(self, each);
    }
}

fn told<T: Part>(part: &T, names: &mut Names) -> Result<Value, String> {
    let mut part = part.clone();
    part.each(&mut *names.give());
    let mut value = serde_json::to_value(part).map_err(|error| error.to_string())?;
    folded(&mut value);
    Ok(value)
}

fn heard<T: Part>(mut value: Value, ids: &mut Ids) -> Result<T, String> {
    unfolded(&mut value)?;
    let mut part: T = read(&value)?;
    part.each(&mut *ids.give());
    if ids.missing {
        return Err("a picture is missing".into());
    }
    Ok(part)
}

fn media_in<T: Part>(part: &T, out: &mut Vec<u32>) {
    let mut look = |kind, id: &mut u32| {
        if kind == Kind::Media {
            out.push(*id);
        }
    };
    part.clone().each(&mut look);
}

struct Teller<'a> {
    old: Names<'a>,
    new: Names<'a>,
    media: Vec<u32>,
}

impl Teller<'_> {
    fn difference<T: Part>(&mut self, old: &T, new: &T) -> Result<Option<Value>, String> {
        let step = tree::change(&told(old, &mut self.old)?, &told(new, &mut self.new)?);
        if step.is_some() {
            media_in(new, &mut self.media);
        }
        Ok(step)
    }

    fn line<T: Part>(
        &mut self,
        kind: Kind,
        [old, new]: [&[Arc<T>]; 2],
    ) -> Result<Option<Value>, String> {
        let mut inside = Map::new();
        let mut added = Vec::new();
        let mut line = Vec::new();
        for part in new {
            line.push(self.new.name(kind, part.id()));
            let Some(at) = old.iter().position(|one| one.id() == part.id()) else {
                media_in(&**part, &mut self.media);
                added.push(told(&**part, &mut self.new)?);
                continue;
            };
            if !Arc::ptr_eq(&old[at], part)
                && old[at] != *part
                && let Some(step) = self.difference(&*old[at], &**part)?
            {
                inside.insert(at.to_string(), step);
            }
        }
        let kept = line.iter().map(|name| *name as usize).eq(0..old.len());
        if kept && inside.is_empty() {
            return Ok(None);
        }
        let line = (!kept).then_some(line);
        Ok(Some(json!({ "at": inside, "line": line, "new": added })))
    }
}

fn media(old: &Presentation, new: &Presentation, used: &[u32]) -> Result<Vec<Value>, String> {
    if used.is_empty() {
        return Ok(Vec::new());
    }
    let known = presentation_media(old);
    let known = |id: u32| known.contains(&MediaId(id)) && old.media(MediaId(id)).is_some();
    let items = new.media.iter();
    items
        .filter(|item| used.contains(&item.id.0) && !known(item.id.0))
        .map(|item| {
            let own = serde_json::to_value(item).map_err(|error| error.to_string())?;
            Ok(json!([own, STANDARD.encode(item.data.as_slice())]))
        })
        .collect()
}

pub fn change(old: &Doc, new: &Doc) -> Result<Option<Value>, String> {
    if Arc::ptr_eq(old, new) {
        return Ok(None);
    }
    let mut teller = Teller {
        old: Names::of(old),
        new: Names::beside(old, new),
        media: Vec::new(),
    };
    let slides = teller.line(Kind::Slide, [&old.slides, &new.slides])?;
    let masters = teller.line(Kind::Master, [&old.masters, &new.masters])?;
    let (before, after) = (head_of(old), head_of(new));
    let head = if before == after {
        None
    } else {
        teller.difference(&before, &after)?
    };
    if slides.is_none() && masters.is_none() && head.is_none() {
        return Ok(None);
    }
    Ok(Some(json!({
        "slides": slides,
        "masters": masters,
        "head": head,
        "media": media(old, new, &teller.media)?,
        "next": new.next_id,
    })))
}

struct Hearer<'a> {
    old: Names<'a>,
    ids: Ids,
}

impl Hearer<'_> {
    fn applied<T: Part>(&mut self, old: &T, step: &Value) -> Result<T, String> {
        let value = tree::changed(&told(old, &mut self.old)?, step)?;
        heard(value, &mut self.ids)
    }

    fn line<T: Part>(&mut self, old: &[Arc<T>], step: &Value) -> Result<Vec<Arc<T>>, String> {
        let mut out = old.to_vec();
        for (at, step) in step["at"].as_object().into_iter().flatten() {
            let at: usize = at.parse().map_err(|_| "a place is missing")?;
            let held = out.get_mut(at).ok_or("the change lies outside")?;
            *held = Arc::new(self.applied(&**held, step)?);
        }
        let Some(line) = step["line"].as_array() else {
            return Ok(out);
        };
        let mut added = step["new"].as_array().into_iter().flatten();
        line.iter()
            .map(|name| {
                let at = name.as_u64().and_then(|name| usize::try_from(name).ok());
                let at = at.ok_or("a place is missing")?;
                match out.get(at) {
                    Some(held) => Ok(held.clone()),
                    None => {
                        let part = added.next().ok_or("a part is missing")?;
                        heard(part.clone(), &mut self.ids).map(Arc::new)
                    }
                }
            })
            .collect()
    }
}

fn received(out: &mut Presentation, step: &Value) -> Result<(), String> {
    for one in step["media"].as_array().into_iter().flatten() {
        let bytes = STANDARD
            .decode(one[1].as_str().unwrap_or_default())
            .map_err(|error| error.to_string())?;
        let mut item: MediaItem = read(&one[0])?;
        item.data = Arc::new(bytes);
        let known = out.media.iter().any(|held| seal(held) == seal(&item));
        if !known {
            item.id = MediaId(foreign());
            out.media.push(item);
        }
    }
    Ok(())
}

pub fn changed(old: &Doc, step: &Value) -> Result<Doc, String> {
    let next = step["next"]
        .as_u64()
        .and_then(|next| u32::try_from(next).ok());
    let next = next.unwrap_or(0).max(old.next_id);
    let mut out = (**old).clone();
    let mut ids = Ids::of(old);
    received(&mut out, step)?;
    ids.know(&out.media);
    let mut hearer = Hearer {
        old: Names::of(old),
        ids,
    };
    out.masters = hearer.line(&old.masters, &step["masters"])?;
    out.slides = hearer.line(&old.slides, &step["slides"])?;
    if !step["head"].is_null() {
        let head: Presentation = hearer.applied(&head_of(old), &step["head"])?;
        out = with_head(head, &out);
    }
    out.next_id = next;
    Ok(Arc::new(out))
}
