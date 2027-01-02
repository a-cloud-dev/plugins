use std::collections::{HashMap, HashSet};

use hayro_interpret::hayro_syntax::object::{
    Array, Dict, MaybeRef, ObjRef, Object, ObjectIdentifier, Stream,
};
use hayro_interpret::hayro_syntax::{Filter, Pdf};

use super::Trouble;
use super::file::File;
use super::shared::holds_any;
use super::used::{KINDS, Used, Uses};

const DEEPEST: usize = 100;
const MOST_OBJECTS: usize = 400_000;
const MOST_BYTES: usize = 64 * 1024 * 1024;

pub struct Copy<'a> {
    pdf: &'a Pdf,
    numbers: HashMap<ObjectIdentifier, u32>,
    pages: HashMap<ObjectIdentifier, Option<u32>>,
    left: Vec<(ObjectIdentifier, u32)>,
    uses: Uses<'a>,
    helds: HashMap<ObjectIdentifier, Dict<'a>>,
    pub elsewhere: HashSet<ObjectIdentifier>,
}

impl<'a> Copy<'a> {
    pub fn new(pdf: &'a Pdf) -> Self {
        let pages = pdf.pages().iter();
        Self {
            pdf,
            numbers: HashMap::new(),
            pages: pages
                .filter_map(|page| Some((page.raw().obj_id()?, None)))
                .collect(),
            left: Vec::new(),
            uses: Uses::default(),
            helds: HashMap::new(),
            elsewhere: HashSet::new(),
        }
    }

    pub fn is_at(&mut self, page: &Dict<'a>, number: u32) {
        if let Some(id) = page.obj_id() {
            self.pages.insert(id, Some(number));
        }
    }

    pub fn entries(
        &mut self,
        file: &mut File<'_>,
        dict: &Dict<'a>,
        left_out: &[&[u8]],
    ) -> Result<Vec<u8>, Trouble> {
        let mut out = Vec::new();
        self.inside(file, &mut out, (dict, left_out), 0)?;
        Ok(out)
    }

    pub fn value(
        &mut self,
        file: &mut File<'_>,
        value: &MaybeRef<Object<'a>>,
    ) -> Result<Vec<u8>, Trouble> {
        let mut out = Vec::new();
        self.put(file, &mut out, value, 0)?;
        Ok(out)
    }

    pub fn resources_of(
        &mut self,
        file: &mut File<'_>,
        page: &Dict<'a>,
        value: &MaybeRef<Object<'a>>,
    ) -> Result<Vec<u8>, Trouble> {
        let xref = self.pdf.xref();
        let held = match value {
            MaybeRef::NotRef(object) => object.clone().into_dict().unwrap_or_default(),
            MaybeRef::Ref(to) => {
                let found = || xref.get::<Dict<'a>>((*to).into()).unwrap_or_default();
                self.helds.entry((*to).into()).or_insert_with(found).clone()
            }
        };
        let used = self.uses.page(page, &held)?;
        self.resources(file, &held, &used)
    }

    fn resources(
        &mut self,
        file: &mut File<'_>,
        held: &Dict<'a>,
        used: &Used,
    ) -> Result<Vec<u8>, Trouble> {
        let mut out = b"<<".to_vec();
        out.extend(self.entries(file, held, &KINDS)?);
        for kind in KINDS {
            let things = self.uses.things(held, kind);
            if things.is_empty() {
                continue;
            }
            put_name(&mut out, kind);
            out.extend_from_slice(b"<<");
            for name in used.names(kind) {
                if let Some(thing) = things.get_raw::<Object<'a>>(name) {
                    put_name(&mut out, name);
                    out.push(b' ');
                    self.put(file, &mut out, &thing, 0)?;
                }
            }
            out.extend_from_slice(b">>");
        }
        out.extend_from_slice(b">>");
        Ok(out)
    }

    pub fn rest(&mut self, file: &mut File) -> Result<(), Trouble> {
        while let Some((id, number)) = self.left.pop() {
            if file.many() > MOST_OBJECTS || file.len() > MOST_BYTES {
                return Err(Trouble::TooLarge);
            }
            match self.pdf.xref().get::<Object<'a>>(id) {
                Some(Object::Stream(stream)) => self.stream(file, number, &stream)?,
                Some(object) => {
                    let mut out = Vec::new();
                    self.object(file, &mut out, &object, 0)?;
                    file.object(number, out);
                }
                None => file.object(number, b"null".to_vec()),
            }
        }
        Ok(())
    }

    fn stream(
        &mut self,
        file: &mut File<'_>,
        number: u32,
        stream: &Stream<'a>,
    ) -> Result<(), Trouble> {
        if stream.filters().contains(&Filter::Crypt) {
            file.object(number, b"null".to_vec());
            return Ok(());
        }
        let held = stream.dict().get::<Dict<'a>>("Resources");
        let xref = self.pdf.xref();
        let Some(held) = held.filter(|held| holds_any(xref, held, &self.elsewhere)) else {
            let entries = self.entries(file, stream.dict(), &[b"Length"])?;
            file.stream(number, &entries, &stream.raw_data());
            return Ok(());
        };
        let left_out: [&[u8]; 3] = [b"Length", b"Resources", b"PieceInfo"];
        let mut entries = self.entries(file, stream.dict(), &left_out)?;
        let (used, _) = self.uses.form(stream, &held, 0)?;
        entries.extend_from_slice(b"/Resources");
        entries.extend(self.resources(file, &held, &used)?);
        file.stream(number, &entries, &stream.raw_data());
        Ok(())
    }

    fn reference(&mut self, file: &mut File<'_>, to: ObjRef) -> Option<u32> {
        let id = to.into();
        if let Some(page) = self.pages.get(&id) {
            return *page;
        }
        let held = self.numbers.entry(id).or_insert_with(|| {
            let number = file.number();
            self.left.push((id, number));
            number
        });
        Some(*held)
    }

    fn leads_nowhere(&self, name: &[u8], value: &MaybeRef<Object<'a>>) -> bool {
        let held = match value {
            MaybeRef::Ref(to) => self.pdf.xref().get::<Object<'a>>((*to).into()),
            MaybeRef::NotRef(object) => Some(object.clone()),
        };
        match (name, held) {
            (b"A", Some(Object::Dict(action))) => action
                .get::<Array<'a>>("D")
                .is_some_and(|to| self.is_left_out(&to)),
            (b"Dest", Some(Object::Array(to))) => self.is_left_out(&to),
            _ => false,
        }
    }

    fn is_left_out(&self, to: &Array<'a>) -> bool {
        let page = to.raw_iter().next().and_then(|page| match page {
            MaybeRef::Ref(to) => self.pages.get(&to.into()),
            MaybeRef::NotRef(_) => None,
        });
        page.is_some_and(Option::is_none)
    }

    fn put(
        &mut self,
        file: &mut File<'_>,
        out: &mut Vec<u8>,
        value: &MaybeRef<Object<'a>>,
        depth: usize,
    ) -> Result<(), Trouble> {
        match value {
            MaybeRef::Ref(to) => {
                let told = self.reference(file, *to).map(|to| format!("{to} 0 R"));
                out.extend_from_slice(told.as_deref().unwrap_or("null").as_bytes());
                Ok(())
            }
            MaybeRef::NotRef(object) => self.object(file, out, object, depth),
        }
    }

    fn object(
        &mut self,
        file: &mut File<'_>,
        out: &mut Vec<u8>,
        object: &Object<'a>,
        depth: usize,
    ) -> Result<(), Trouble> {
        if depth > DEEPEST {
            return Err(Trouble::Damaged);
        }
        match object {
            Object::Null(_) | Object::Stream(_) => out.extend_from_slice(b"null"),
            Object::Boolean(is) => out.extend_from_slice(is.to_string().as_bytes()),
            Object::Number(number) => out.extend_from_slice(number.as_f64().to_string().as_bytes()),
            Object::String(string) => put_string(out, string.as_bytes()),
            Object::Name(name) => put_name(out, name),
            Object::Dict(dict) if dict.contains_key("ByteRange") => out.extend_from_slice(b"null"),
            Object::Dict(dict) => {
                out.extend_from_slice(b"<<");
                self.inside(file, out, (dict, &[]), depth)?;
                out.extend_from_slice(b">>");
            }
            Object::Array(array) => self.array(file, out, array, depth)?,
        }
        Ok(())
    }

    fn array(
        &mut self,
        file: &mut File<'_>,
        out: &mut Vec<u8>,
        array: &Array<'a>,
        depth: usize,
    ) -> Result<(), Trouble> {
        out.push(b'[');
        for value in array.raw_iter() {
            self.put(file, out, &value, depth + 1)?;
            out.push(b' ');
        }
        out.push(b']');
        Ok(())
    }

    fn inside(
        &mut self,
        file: &mut File<'_>,
        out: &mut Vec<u8>,
        (dict, left_out): (&Dict<'a>, &[&[u8]]),
        depth: usize,
    ) -> Result<(), Trouble> {
        for (name, value) in dict.entries() {
            if left_out.contains(&name.as_ref()) || self.leads_nowhere(&name, &value) {
                continue;
            }
            put_name(out, &name);
            out.push(b' ');
            self.put(file, out, &value, depth + 1)?;
        }
        Ok(())
    }
}

fn put_name(out: &mut Vec<u8>, name: &[u8]) {
    out.push(b'/');
    for byte in name {
        if byte.is_ascii_alphanumeric() || b"-_.+*,:;@!?".contains(byte) {
            out.push(*byte);
        } else {
            out.extend_from_slice(format!("#{byte:02X}").as_bytes());
        }
    }
}

pub fn put_string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.push(b'(');
    for byte in bytes {
        match byte {
            b'(' | b')' | b'\\' => out.extend_from_slice(&[b'\\', *byte]),
            b'\r' => out.extend_from_slice(b"\\r"),
            _ => out.push(*byte),
        }
    }
    out.push(b')');
}
