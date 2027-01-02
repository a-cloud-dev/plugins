mod attached;
mod copy;
mod file;
mod forms;
mod shared;
#[cfg(test)]
mod tests;
mod used;

use std::collections::HashSet;

use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{Dict, MaybeRef, Object, Rect, Stream};
use hayro_interpret::hayro_syntax::page::{Page, Rotation};

use super::{Document, Trouble, size};
pub use attached::{Losses, losses};
use copy::Copy;
use file::File;
pub use file::Sink;
pub(super) use shared::Shares;

type Value<'a> = MaybeRef<Object<'a>>;

const HIGHEST: usize = 50;
const OF_A_PAGE: [&[u8]; 8] = [
    b"Type",
    b"Parent",
    b"Rotate",
    b"MediaBox",
    b"CropBox",
    b"Resources",
    b"StructParents",
    b"PieceInfo",
];
const FROM_ABOVE: [&str; 2] = ["MediaBox", "CropBox"];
const OF_THE_WHOLE: [&[u8]; 11] = [
    b"Type",
    b"Pages",
    b"AcroForm",
    b"OCProperties",
    b"Perms",
    b"DSS",
    b"Extensions",
    b"PageLabels",
    b"PieceInfo",
    b"Names",
    b"AF",
];
const OF_A_PART: [&str; 3] = ["Lang", "ViewerPreferences", "OutputIntents"];
const OF_A_FORM: [&[u8]; 3] = [b"Fields", b"XFA", b"SigFlags"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Leaf {
    pub source: usize,
    pub page: usize,
    pub turns: u8,
}

pub struct Shape(Vec<((f64, f64), usize)>);

impl Shape {
    #[must_use]
    pub fn fits(&self, made: Vec<u8>) -> bool {
        let Ok(made) = Document::open(made) else {
            return false;
        };
        let pages = made.0.pages().iter();
        made.pages() == self.0.len()
            && pages
                .zip(&self.0)
                .all(|(page, told)| (size(page), written(page)) == *told)
    }
}

pub fn bound(sources: &[Document], leaves: &[Leaf], sink: &mut dyn Sink) -> Result<Shape, Trouble> {
    let mut binder = Binder::new(sources, leaves, sink)?;
    let pages = binder.pages()?;
    let root = binder.root(pages)?;
    let about = binder.about()?;
    for copy in &mut binder.copies {
        copy.rest(&mut binder.file)?;
    }
    binder.file.finished(root, about);
    let shape = |leaf: &Leaf| {
        let page = page(sources, leaf)?;
        let (wide, high) = size(page);
        let size = if leaf.turns % 2 == 1 {
            (high, wide)
        } else {
            (wide, high)
        };
        Ok((size, written(page)))
    };
    leaves
        .iter()
        .map(shape)
        .collect::<Result<_, _>>()
        .map(Shape)
}

struct Binder<'a, 's> {
    sources: &'a [Document],
    leaves: &'a [Leaf],
    copies: Vec<Copy<'a>>,
    numbers: Vec<u32>,
    whole: Vec<bool>,
    file: File<'s>,
}

impl<'a, 's> Binder<'a, 's> {
    fn new(
        sources: &'a [Document],
        leaves: &'a [Leaf],
        sink: &'s mut dyn Sink,
    ) -> Result<Self, Trouble> {
        let mut seen = HashSet::new();
        let mut file = File::new(sink);
        let mut copies: Vec<Copy<'a>> = sources.iter().map(|one| Copy::new(&one.0)).collect();
        let mut numbers = Vec::new();
        for leaf in leaves {
            let number = file.number();
            let copy = copies.get_mut(leaf.source).ok_or(Trouble::Damaged)?;
            copy.is_at(page(sources, leaf)?.raw(), number);
            numbers.push(number);
            if !seen.insert((leaf.source, leaf.page)) {
                return Err(Trouble::Damaged);
            }
        }
        if leaves.is_empty() {
            return Err(Trouble::Damaged);
        }
        let taken = |at: usize| leaves.iter().filter(|leaf| leaf.source == at).count();
        let whole = sources.iter().enumerate();
        let whole: Vec<bool> = whole.map(|(at, one)| taken(at) == one.pages()).collect();
        for (at, source) in sources.iter().enumerate().filter(|(at, _)| !whole[*at]) {
            let kept = leaves.iter().filter(|leaf| leaf.source == at);
            let kept: Vec<usize> = kept.map(|leaf| leaf.page).collect();
            copies[at].elsewhere = source.1.get_or_init(|| Shares::of(source)).left(&kept);
        }
        Ok(Self {
            whole,
            sources,
            leaves,
            copies,
            numbers,
            file,
        })
    }

    fn first(&self) -> usize {
        self.leaves.first().map_or(0, |leaf| leaf.source)
    }

    fn pages(&mut self) -> Result<u32, Trouble> {
        let above = self.file.number();
        for (leaf, number) in self.leaves.iter().zip(&self.numbers) {
            let page = page(self.sources, leaf)?;
            let source = &self.sources[leaf.source];
            let copy = &mut self.copies[leaf.source];
            let mut body = format!("<</Type/Page/Parent {above} 0 R").into_bytes();
            let turned = (turns(page) + u32::from(leaf.turns)) % 4 * 90;
            body.extend_from_slice(format!("/Rotate {turned}").as_bytes());
            if above_it(page.raw(), "MediaBox").is_none() {
                body.extend_from_slice(area(page.media_box()).as_bytes());
            }
            for name in FROM_ABOVE {
                if let Some(value) = above_it(page.raw(), name) {
                    body.extend_from_slice(format!("/{name} ").as_bytes());
                    body.extend(copy.value(&mut self.file, &value)?);
                }
            }
            if let Some(value) = above_it(page.raw(), "Resources") {
                body.extend_from_slice(b"/Resources ");
                let shares = source.1.get();
                if shares.is_some_and(|one| one.touches(leaf.page, &copy.elsewhere)) {
                    body.extend(copy.resources_of(&mut self.file, page.raw(), &value)?);
                } else {
                    body.extend(copy.value(&mut self.file, &value)?);
                }
            }
            if leaf.source == self.leaves[0].source
                && self.whole[leaf.source]
                && let Some(value) = page.raw().get_raw::<Object<'_>>("StructParents")
            {
                body.extend_from_slice(b"/StructParents ");
                body.extend(copy.value(&mut self.file, &value)?);
            }
            body.extend(copy.entries(&mut self.file, page.raw(), &OF_A_PAGE)?);
            body.extend_from_slice(b">>");
            self.file.object(*number, body);
        }
        let kids: Vec<String> = self
            .numbers
            .iter()
            .map(|one| format!("{one} 0 R"))
            .collect();
        let tree = format!(
            "<</Type/Pages/Count {}/Kids[{}]>>",
            kids.len(),
            kids.join(" ")
        );
        self.file.object(above, tree.into_bytes());
        Ok(above)
    }

    fn root(&mut self, pages: u32) -> Result<u32, Trouble> {
        let number = self.file.number();
        let first = self.first();
        let mut body = format!("<</Type/Catalog/Pages {pages} 0 R").into_bytes();
        if let Some(root) = catalog(&self.sources[first].0) {
            let copy = &mut self.copies[first];
            if self.whole[first] {
                body.extend(copy.entries(&mut self.file, &root, &OF_THE_WHOLE)?);
            } else {
                for name in OF_A_PART {
                    if let Some(value) = root.get_raw::<Object<'_>>(name) {
                        body.extend_from_slice(format!("/{name} ").as_bytes());
                        body.extend(copy.value(&mut self.file, &value)?);
                    }
                }
            }
        }
        body.extend(self.attached()?);
        body.extend(self.form()?);
        body.extend(self.layers()?);
        body.extend_from_slice(b">>");
        self.file.object(number, body);
        Ok(number)
    }

    fn form(&mut self) -> Result<Vec<u8>, Trouble> {
        let mut held = Vec::new();
        let mut more = Vec::new();
        for (at, source) in self.sources.iter().enumerate() {
            let form = catalog(&source.0).and_then(|root| root.get::<Dict<'_>>("AcroForm"));
            let Some(form) = form else {
                continue;
            };
            let pages = self.leaves.iter().filter(|leaf| leaf.source == at);
            let pages: Vec<&Page<'_>> = pages
                .filter_map(|leaf| page(self.sources, leaf).ok())
                .collect();
            let kept = forms::fields(&form, &pages);
            if kept.is_empty() {
                continue;
            }
            for field in kept {
                held.extend(self.copies[at].value(&mut self.file, &field)?);
                held.push(b' ');
            }
            if more.is_empty() {
                more = self.copies[at].entries(&mut self.file, &form, &OF_A_FORM)?;
            }
        }
        if held.is_empty() {
            return Ok(held);
        }
        Ok([b"/AcroForm<</Fields[", held.as_slice(), b"]", &more, b">>"].concat())
    }

    fn layers(&mut self) -> Result<Vec<u8>, Trouble> {
        let mut found = Vec::new();
        for (at, source) in self.sources.iter().enumerate() {
            let is_used = self.leaves.iter().any(|leaf| leaf.source == at);
            let layers = catalog(&source.0).and_then(|root| root.get::<Dict<'_>>("OCProperties"));
            found.extend(layers.filter(|_| is_used).map(|layers| (at, layers)));
        }
        if let [(at, layers)] = found.as_slice() {
            let entries = self.copies[*at].entries(&mut self.file, layers, &[])?;
            return Ok([b"/OCProperties<<", entries.as_slice(), b">>"].concat());
        }
        let mut lists: [Vec<u8>; 2] = Default::default();
        for (at, layers) in &found {
            let shown = layers.get::<Dict<'_>>("D").unwrap_or_default();
            let is_hidden = shown
                .get::<Object<'_>>("BaseState")
                .and_then(Object::into_name)
                .is_some_and(|name| name.as_ref() == b"OFF");
            let off = if is_hidden {
                (layers, "OCGs")
            } else {
                (&shown, "OFF")
            };
            for (list, (dict, name)) in lists.iter_mut().zip([(layers, "OCGs"), off]) {
                for one in dict
                    .get::<Object<'_>>(name)
                    .and_then(Object::into_array)
                    .iter()
                    .flat_map(|all| all.raw_iter())
                {
                    list.extend(self.copies[*at].value(&mut self.file, &one)?);
                    list.push(b' ');
                }
            }
        }
        let [all, off] = lists;
        if all.is_empty() {
            return Ok(all);
        }
        Ok([
            b"/OCProperties<</OCGs[",
            all.as_slice(),
            b"]/D<</OFF[",
            &off,
            b"]>>>>",
        ]
        .concat())
    }

    fn about(&mut self) -> Result<Option<u32>, Trouble> {
        let first = self.first();
        let told = self.sources[first].0.metadata();
        let entries = [
            ("Title", &told.title),
            ("Author", &told.author),
            ("Subject", &told.subject),
            ("Keywords", &told.keywords),
        ];
        let mut body = Vec::new();
        for (name, value) in entries {
            if let Some(value) = value.as_deref().filter(|_| self.whole[first]) {
                body.extend_from_slice(format!("/{name}").as_bytes());
                copy::put_string(&mut body, value);
            }
        }
        if body.is_empty() {
            return Ok(None);
        }
        let number = self.file.number();
        self.file
            .object(number, [b"<<", body.as_slice(), b">>"].concat());
        Ok(Some(number))
    }
}

fn page<'a>(sources: &'a [Document], leaf: &Leaf) -> Result<&'a Page<'a>, Trouble> {
    let source = sources.get(leaf.source).ok_or(Trouble::Damaged)?;
    source.0.pages().get(leaf.page).ok_or(Trouble::Damaged)
}

fn catalog(pdf: &Pdf) -> Option<Dict<'_>> {
    pdf.xref().get(pdf.xref().root_id())
}

fn above_it<'a>(page: &Dict<'a>, name: &str) -> Option<MaybeRef<Object<'a>>> {
    let mut at = page.clone();
    for _ in 0..HIGHEST {
        if let Some(value) = at.get_raw::<Object<'a>>(name) {
            return Some(value);
        }
        at = at.get::<Dict<'a>>("Parent")?;
    }
    None
}

fn turns(page: &Page<'_>) -> u32 {
    match page.rotation() {
        Rotation::None => 0,
        Rotation::Horizontal => 1,
        Rotation::Flipped => 2,
        Rotation::FlippedHorizontal => 3,
    }
}

fn area(Rect { x0, y0, x1, y1 }: Rect) -> String {
    format!("/MediaBox[{x0} {y0} {x1} {y1}]")
}

fn written(page: &Page<'_>) -> usize {
    match page.raw().get::<Object<'_>>("Contents") {
        Some(Object::Stream(stream)) => stream.raw_data().len(),
        Some(Object::Array(parts)) => {
            let parts = parts.iter::<Stream<'_>>();
            parts.map(|part| part.raw_data().len()).sum()
        }
        _ => 0,
    }
}
