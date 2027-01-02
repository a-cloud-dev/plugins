use std::collections::{BTreeMap, HashSet};

use hayro_interpret::hayro_syntax::object::{Array, Dict, MaybeRef, Name, Object, String as Words};

use super::super::Document;
use super::{Binder, Leaf, Trouble, Value, catalog, copy};

const DEEPEST: usize = 32;
const MOST: usize = 1_000;
const NAMED: usize = 10;
const LONGEST: usize = 120;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    pub files: Vec<String>,
    pub has_bookmarks: bool,
}

fn has_start(leaves: &[Leaf], source: usize) -> bool {
    leaves
        .iter()
        .any(|leaf| leaf.source == source && leaf.page == 0)
}

fn branch<'a>(node: &Dict<'a>, found: &mut Vec<(Vec<u8>, Value<'a>)>, depth: usize) {
    if let Some(names) = node.get::<Array<'a>>("Names") {
        let keys = names.iter::<Object<'a>>().step_by(2);
        let files = names.raw_iter().skip(1).step_by(2);
        for (key, file) in keys.zip(files) {
            if let Object::String(key) = key
                && found.len() < MOST
            {
                found.push((key.as_bytes().to_vec(), file));
            }
        }
    }
    if depth < DEEPEST
        && let Some(kids) = node.get::<Array<'a>>("Kids")
    {
        for kid in kids.iter::<Dict<'a>>().take(MOST) {
            if found.len() < MOST {
                branch(&kid, found, depth + 1);
            }
        }
    }
}

pub(super) fn enclosed(source: &Document) -> Vec<(Vec<u8>, Value<'_>)> {
    let mut found = Vec::new();
    let names = catalog(&source.0).and_then(|root| root.get::<Dict<'_>>("Names"));
    if let Some(tree) = names.and_then(|names| names.get::<Dict<'_>>("EmbeddedFiles")) {
        branch(&tree, &mut found, 0);
    }
    found
}

fn belonging<'a>(dict: &Dict<'a>) -> Vec<Value<'a>> {
    let all = dict.get::<Array<'a>>("AF");
    all.iter().flat_map(Array::raw_iter).take(MOST).collect()
}

fn read(bytes: &[u8]) -> String {
    let text = match bytes {
        [0xFE, 0xFF, rest @ ..] => {
            let pairs = rest.as_chunks::<2>().0.iter();
            let units: Vec<u16> = pairs.map(|two| u16::from_be_bytes(*two)).collect();
            String::from_utf16_lossy(&units)
        }
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => bytes.iter().map(|byte| char::from(*byte)).collect(),
    };
    let shown = text.chars().filter(|one| !one.is_control());
    shown.take(LONGEST).collect()
}

fn name_of(file: &Dict<'_>) -> Option<String> {
    let name = ["UF", "F", "Desc"]
        .into_iter()
        .find_map(|key| file.get::<Words<'_>>(key));
    name.map(|name| read(name.as_bytes()))
}

fn on_page<'a>(page: &Dict<'a>) -> Vec<Dict<'a>> {
    let clips = page.get::<Array<'a>>("Annots");
    let clips = clips
        .iter()
        .flat_map(Array::iter::<Dict<'a>>)
        .filter(|one| {
            let kind = one.get::<Name<'a>>("Subtype");
            kind.is_some_and(|kind| kind.as_ref() == b"FileAttachment")
        });
    let clipped = clips.filter_map(|one| one.get::<Dict<'a>>("FS"));
    let all = page.get::<Array<'a>>("AF");
    clipped
        .chain(all.iter().flat_map(Array::iter::<Dict<'a>>))
        .collect()
}

fn with_it(source: &Document) -> Vec<String> {
    let mut names = Vec::new();
    let mut listed = HashSet::new();
    let Some(root) = catalog(&source.0) else {
        return names;
    };
    for (key, file) in enclosed(source) {
        let dict = match file {
            MaybeRef::Ref(to) => source.0.xref().get::<Dict<'_>>(to.into()),
            MaybeRef::NotRef(object) => object.into_dict(),
        };
        listed.extend(dict.as_ref().and_then(Dict::obj_id));
        names.push(
            dict.as_ref()
                .and_then(name_of)
                .unwrap_or_else(|| read(&key)),
        );
    }
    let all = root.get::<Array<'_>>("AF");
    names.extend(
        all.iter()
            .flat_map(Array::iter::<Dict<'_>>)
            .filter(|file| file.obj_id().is_none_or(|id| !listed.contains(&id)))
            .map(|file| name_of(&file).unwrap_or_default()),
    );
    names
}

#[must_use]
pub fn losses(sources: &[Document], results: &[Vec<Leaf>]) -> Losses {
    let kept: HashSet<(usize, usize)> = results
        .iter()
        .flatten()
        .map(|leaf| (leaf.source, leaf.page))
        .collect();
    let mut lost = Losses::default();
    for (at, source) in sources.iter().enumerate() {
        let mut names = Vec::new();
        if !kept.contains(&(at, 0)) {
            names.extend(with_it(source));
        }
        for (page, held) in source.0.pages().iter().enumerate() {
            if !kept.contains(&(at, page)) {
                let files = on_page(held.raw());
                names.extend(files.iter().map(|file| name_of(file).unwrap_or_default()));
            }
        }
        for name in names {
            if lost.files.len() < NAMED && !lost.files.contains(&name) {
                lost.files.push(name);
            }
        }
        let outline = catalog(&source.0).and_then(|root| root.get::<Dict<'_>>("Outlines"));
        let is_whole = results.iter().any(|leaves| {
            let of_it = leaves.iter().filter(|leaf| leaf.source == at).count();
            leaves.first().is_some_and(|leaf| leaf.source == at) && of_it == source.pages()
        });
        lost.has_bookmarks |= !is_whole && outline.is_some_and(|one| one.contains_key("First"));
    }
    lost
}

impl Binder<'_, '_> {
    pub(super) fn attached(&mut self) -> Result<Vec<u8>, Trouble> {
        let mut files: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
        let mut belongs = Vec::new();
        for (at, source) in self.sources.iter().enumerate() {
            if !has_start(self.leaves, at) {
                continue;
            }
            for (mut key, file) in enclosed(source) {
                if files.contains_key(&key) {
                    key = format!("{at}-{}", files.len()).into_bytes();
                }
                files.insert(key, self.copies[at].value(&mut self.file, &file)?);
            }
            for file in catalog(&source.0).iter().flat_map(belonging) {
                belongs.extend(self.copies[at].value(&mut self.file, &file)?);
                belongs.push(b' ');
            }
        }
        let first = self.first();
        let names = catalog(&self.sources[first].0).and_then(|root| root.get::<Dict<'_>>("Names"));
        let mut held = match names.filter(|_| self.whole[first]) {
            Some(names) => {
                self.copies[first].entries(&mut self.file, &names, &[b"EmbeddedFiles"])?
            }
            None => Vec::new(),
        };
        if !files.is_empty() {
            held.extend_from_slice(b"/EmbeddedFiles<</Names[");
            for (key, file) in files {
                copy::put_string(&mut held, &key);
                held.extend(file);
            }
            held.extend_from_slice(b"]>>");
        }
        let mut out = Vec::new();
        if !held.is_empty() {
            out.extend([b"/Names<<", held.as_slice(), b">>"].concat());
        }
        if !belongs.is_empty() {
            out.extend([b"/AF[", belongs.as_slice(), b"]"].concat());
        }
        Ok(out)
    }
}
