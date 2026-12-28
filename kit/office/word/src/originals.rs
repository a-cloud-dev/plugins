use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_engine::cmd::objects::PictureLook;
use wordcraft_engine::doc::Document;
use wordcraft_engine::doc::para::InlineObject;
use wordcraft_engine::doc::props::Rgb;

const COMMANDS: &str = "picture.";
const PART: &str = "customxml/pictures.xml";
const PARTS: &str = "wordcraft:embedded.parts";
const ROOTS: &str = "wordcraft:customXml.roots";
const RELATION: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/customXml";
const OPEN: &str = "<pictures xmlns=\"urn:a-cloud:pictures\">";
const CLOSE: &str = "</pictures>";

const HEAD: usize = 256;

type Media = BTreeMap<String, Arc<Vec<u8>>>;

#[derive(Clone, Default, Serialize, Deserialize)]
struct Held {
    looks: Vec<Look>,
    pictures: BTreeMap<String, String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Look {
    drawn: String,
    original: String,
    base: Option<String>,
    effect: Option<String>,
    style: Option<String>,
    border: Option<(Rgb, u32)>,
}

fn mark(bytes: &[u8]) -> String {
    let mixed = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |mixed, byte| {
        (mixed ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{:x}-{mixed:x}", bytes.len())
}

fn written(held: &Held) -> Option<Vec<u8>> {
    let text = serde_json::to_string(held).ok()?;
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";
    Some(format!("{head}{OPEN}{text}{CLOSE}").into_bytes())
}

fn read(bytes: &[u8]) -> Option<Held> {
    let text = std::str::from_utf8(bytes.get(start(bytes)?..)?).ok()?;
    let text = text.split(CLOSE).next()?;
    serde_json::from_str(&text.replace("&lt;", "<").replace("&amp;", "&")).ok()
}

fn start(bytes: &[u8]) -> Option<usize> {
    let mut places = bytes.windows(OPEN.len()).take(HEAD);
    places
        .position(|text| text == OPEN.as_bytes())
        .map(|at| at + OPEN.len())
}

fn part(document: &Document) -> Option<(&String, &Arc<Vec<u8>>)> {
    let mut parts = document.passthrough.iter();
    parts.find(|(_, bytes)| start(bytes).is_some())
}

fn found(document: &Document) -> Option<(String, Held)> {
    let (name, bytes) = part(document)?;
    Some((name.clone(), read(bytes)?))
}

pub(crate) fn step(old: &Document, new: &Document) -> Option<Value> {
    let [old, new] = [old, new].map(|document| part(document).map(|(_, bytes)| bytes));
    let held = |bytes: &Arc<Vec<u8>>| read(bytes).unwrap_or_default();
    (old != new).then(|| json!(new.map(held).unwrap_or_default()))
}

pub(crate) fn stepped(document: &mut Document, step: &Value) -> Result<(), String> {
    if !step.is_null() {
        let held = Held::deserialize(step).map_err(|error| error.to_string())?;
        put(document, &held);
    }
    Ok(())
}

pub(crate) fn joined(out: &mut Document, theirs: &Document) {
    if step(out, theirs).is_none() {
        return;
    }
    let mut held = found(out).map(|(_, held)| held).unwrap_or_default();
    let Some((_, other)) = found(theirs) else {
        return;
    };
    for look in other.looks {
        if held.looks.iter().all(|one| one.drawn != look.drawn) {
            held.looks.push(look);
        }
    }
    held.pictures.extend(other.pictures);
    put(out, &held);
}

fn without(document: &mut Document, name: &str) {
    document.passthrough.remove(name);
    for list in [PARTS, ROOTS] {
        let Some(lines) = document.passthrough.get(list) else {
            continue;
        };
        let lines = String::from_utf8_lossy(lines);
        let own = |line: &&str| !line.split('\t').any(|word| word == name);
        let left: String = lines
            .lines()
            .filter(own)
            .map(|line| format!("{line}\n"))
            .collect();
        if left.is_empty() {
            document.passthrough.remove(list);
        } else {
            document
                .passthrough
                .insert(list.into(), Arc::new(left.into_bytes()));
        }
    }
}

fn put(document: &mut Document, held: &Held) {
    if let Some((name, _)) = found(document) {
        without(document, &name);
    }
    let Some(content) = written(held).filter(|_| !held.looks.is_empty()) else {
        return;
    };
    let lines = [
        (PARTS, format!("P\t{PART}\tapplication/xml\n")),
        (ROOTS, format!("D\t{RELATION}\t{PART}\n")),
    ];
    for (list, line) in lines {
        let kept = document.passthrough.entry(list.into()).or_default();
        Arc::make_mut(kept).extend(line.into_bytes());
    }
    document.passthrough.insert(PART.into(), Arc::new(content));
}

type Wants<'a> = &'a dyn Fn(&InlineObject) -> bool;

fn holds(object: &InlineObject, wants: Wants) -> bool {
    match object {
        InlineObject::Group { children, .. } => children.iter().any(|one| holds(&one.obj, wants)),
        one => wants(one),
    }
}

fn change(object: &mut InlineObject, wants: Wants, apply: &mut dyn FnMut(&mut InlineObject)) {
    match object {
        InlineObject::Group { children, .. } => children
            .iter_mut()
            .for_each(|one| change(&mut one.obj, wants, apply)),
        one if wants(one) => apply(one),
        _ => {}
    }
}

pub(crate) fn pictures_mut(
    document: &mut Document,
    wants: Wants,
    apply: &mut dyn FnMut(&mut InlineObject),
) {
    document.objects_mut(&|object| holds(object, wants), &mut |object| {
        change(object, wants, apply);
    });
}

fn shown(document: &Document) -> BTreeSet<String> {
    let names = std::cell::RefCell::new(BTreeSet::new());
    let look = |object: &InlineObject| {
        if let InlineObject::Image { media, .. } = object {
            names.borrow_mut().insert(media.clone());
        }
        false
    };
    pictures_mut(&mut document.clone(), &look, &mut |_| {});
    names.into_inner()
}

impl Held {
    fn of(session: &Session) -> Self {
        let mut held = Self::default();
        let media = &session.doc.media;
        for name in shown(&session.doc) {
            let (Some(drawn), Some(original)) = (media.get(&name), session.originals.get(&name))
            else {
                continue;
            };
            if *original == name {
                continue;
            }
            let look = session.picture_looks.get(&name);
            let look = look.filter(|look| Arc::ptr_eq(&look.drawn, drawn));
            let Some(original) = held.keep(media, original) else {
                continue;
            };
            let base = look.and_then(|look| held.keep(media, &look.base));
            held.looks.push(Look {
                drawn: mark(drawn),
                original,
                base,
                effect: look.and_then(|look| look.effect.clone()),
                style: look.and_then(|look| look.style.clone()),
                border: look.and_then(|look| look.border),
            });
        }
        held
    }

    fn keep(&mut self, media: &Media, name: &str) -> Option<String> {
        let bytes = media.get(name)?;
        let ending = name.rsplit('.').next().unwrap_or_default();
        let key = format!("{}.{ending}", mark(bytes));
        let text = || STANDARD.encode(bytes.as_slice());
        self.pictures.entry(key.clone()).or_insert_with(text);
        Some(key)
    }

    fn back(&self, document: &mut Document, key: &str) -> Option<String> {
        let bytes = STANDARD.decode(self.pictures.get(key)?).ok()?;
        let ending = key.rsplit('.').next().unwrap_or_default();
        Some(document.add_media(bytes, ending))
    }
}

pub(crate) fn recalled(session: &mut Session, id: &str) {
    if !id.starts_with(COMMANDS) {
        return;
    }
    let Some((_, held)) = found(&session.doc) else {
        return;
    };
    let names = session.doc.media.iter();
    let names: BTreeMap<_, _> = names
        .map(|(name, bytes)| (mark(bytes), name.clone()))
        .collect();
    for look in &held.looks {
        let Some(name) = names.get(&look.drawn) else {
            continue;
        };
        if session.originals.contains_key(name) {
            continue;
        }
        let Some(original) = held.back(&mut session.doc, &look.original) else {
            continue;
        };
        session.originals.insert(name.clone(), original);
        let base = look.base.as_ref();
        let base = base.and_then(|base| held.back(&mut session.doc, base));
        if let (Some(base), Some(drawn)) = (base, session.doc.media.get(name)) {
            let look = PictureLook {
                base,
                effect: look.effect.clone(),
                style: look.style.clone(),
                border: look.border,
                drawn: drawn.clone(),
            };
            session.picture_looks.insert(name.clone(), look);
        }
    }
}

pub(crate) fn kept(session: &mut Session, id: &str) {
    if id.starts_with(COMMANDS) {
        let held = Held::of(session);
        if found(&session.doc).is_some() || !held.looks.is_empty() {
            put(&mut session.doc, &held);
        }
    }
}

pub(crate) fn needed(document: &Document) -> Cow<'_, Document> {
    let Some((_, mut held)) = found(document) else {
        return Cow::Borrowed(document);
    };
    let names = shown(document).into_iter();
    let marks: BTreeSet<_> = names
        .filter_map(|name| document.media.get(&name).map(|bytes| mark(bytes)))
        .collect();
    let all = held.looks.len();
    held.looks.retain(|look| marks.contains(&look.drawn));
    if held.looks.len() == all {
        return Cow::Borrowed(document);
    }
    let used = |key: &String| {
        let mut looks = held.looks.iter();
        looks.any(|look| look.original == *key || look.base.as_ref() == Some(key))
    };
    held.pictures.retain(|key, _| used(key));
    let mut document = document.clone();
    put(&mut document, &held);
    Cow::Owned(document)
}
