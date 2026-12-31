use miniz_oxide::deflate::compress_to_vec_zlib;

const TOGETHER: usize = 100;
const LEVEL: u8 = 6;
const GIVEN_AT: usize = 256 * 1024;

pub trait Sink {
    fn take(&mut self, bytes: &[u8]);
}

impl Sink for Vec<u8> {
    fn take(&mut self, bytes: &[u8]) {
        self.extend_from_slice(bytes);
    }
}

#[derive(Clone, Copy)]
enum Place {
    Nowhere,
    At(usize),
    Within(u32, usize),
}

pub struct File<'s> {
    sink: &'s mut dyn Sink,
    given: usize,
    bytes: Vec<u8>,
    places: Vec<Place>,
    small: Vec<(u32, Vec<u8>)>,
}

impl<'s> File<'s> {
    pub fn new(sink: &'s mut dyn Sink) -> Self {
        Self {
            sink,
            given: 0,
            bytes: b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec(),
            places: vec![Place::Nowhere],
            small: Vec::new(),
        }
    }

    pub fn number(&mut self) -> u32 {
        self.places.push(Place::Nowhere);
        u32::try_from(self.places.len() - 1).unwrap_or(u32::MAX)
    }

    pub fn many(&self) -> usize {
        self.places.len()
    }

    pub fn len(&self) -> usize {
        self.given + self.bytes.len()
    }

    pub fn object(&mut self, number: u32, body: Vec<u8>) {
        self.small.push((number, body));
    }

    pub fn stream(&mut self, number: u32, entries: &[u8], data: &[u8]) {
        self.settle(number, Place::At(self.len()));
        self.say(&format!("{number} 0 obj\n<<"));
        self.bytes.extend_from_slice(entries);
        self.say(&format!("/Length {}>>\nstream\n", data.len()));
        if self.bytes.len() + data.len() < GIVEN_AT {
            self.bytes.extend_from_slice(data);
        } else {
            self.give();
            self.sink.take(data);
            self.given += data.len();
        }
        self.say("\nendstream\nendobj\n");
    }

    fn give(&mut self) {
        self.sink.take(&self.bytes);
        self.given += self.bytes.len();
        self.bytes.clear();
    }

    pub fn finished(mut self, root: u32, about: Option<u32>) {
        let small = std::mem::take(&mut self.small);
        for part in small.chunks(TOGETHER) {
            self.together(part);
        }
        let number = self.number();
        let start = self.len();
        self.settle(number, Place::At(start));
        let table: Vec<u8> = self.places.iter().flat_map(|place| row(*place)).collect();
        let about = about.map_or_else(String::new, |about| format!("/Info {about} 0 R"));
        let entries = format!(
            "/Type/XRef/Size {}/W[1 4 2]/Root {root} 0 R{about}/Filter/FlateDecode",
            self.places.len()
        );
        self.stream(
            number,
            entries.as_bytes(),
            &compress_to_vec_zlib(&table, LEVEL),
        );
        self.say(&format!("startxref\n{start}\n%%EOF\n"));
        self.give();
    }

    fn together(&mut self, part: &[(u32, Vec<u8>)]) {
        let own = self.number();
        let mut heads = String::new();
        let mut bodies = Vec::new();
        for (at, (number, body)) in part.iter().enumerate() {
            heads.push_str(&format!("{number} {} ", bodies.len()));
            bodies.extend_from_slice(body);
            bodies.push(b'\n');
            self.settle(*number, Place::Within(own, at));
        }
        let entries = format!(
            "/Type/ObjStm/N {}/First {}/Filter/FlateDecode",
            part.len(),
            heads.len()
        );
        let whole = [heads.as_bytes(), &bodies].concat();
        self.stream(
            own,
            entries.as_bytes(),
            &compress_to_vec_zlib(&whole, LEVEL),
        );
    }

    fn settle(&mut self, number: u32, place: Place) {
        let at = usize::try_from(number).unwrap_or(usize::MAX);
        if let Some(held) = self.places.get_mut(at) {
            *held = place;
        }
    }

    fn say(&mut self, text: &str) {
        self.bytes.extend_from_slice(text.as_bytes());
    }
}

fn row(place: Place) -> [u8; 7] {
    let (kind, first, second) = match place {
        Place::Nowhere => (0, 0, 0),
        Place::At(at) => (1, u32::try_from(at).unwrap_or_default(), 0),
        Place::Within(stream, at) => (2, stream, u16::try_from(at).unwrap_or_default()),
    };
    let [a, b, c, d] = first.to_be_bytes();
    let [e, f] = second.to_be_bytes();
    [kind, a, b, c, d, e, f]
}
