use super::canon::{Body, Form, Hash, name_of};
use super::dkim::Signature;
use crate::mime;

const LARGEST_HEAD: usize = 256 * 1024;

#[derive(Default)]
pub struct Witness {
    head: Vec<u8>,
    is_inside: bool,
    looked: usize,
    from: Vec<String>,
    signatures: Vec<Signature>,
    simple: Option<Body>,
    relaxed: Option<Body>,
}

pub struct Seen {
    pub from: Option<String>,
    pub signatures: Vec<(Signature, (Hash, u64))>,
}

pub fn fields(head: &[u8]) -> Vec<&[u8]> {
    let mut all = Vec::new();
    let (mut start, mut place) = (0, 0);
    for line in head.split_inclusive(|byte| *byte == b'\n') {
        if place > start && !matches!(line.first(), Some(b' ' | b'\t')) {
            all.push(&head[start..place]);
            start = place;
        }
        place += line.len();
    }
    if place > start {
        all.push(&head[start..place]);
    }
    all
}

fn domain_of(address: &str) -> Option<String> {
    let (_, domain) = address.rsplit_once('@')?;
    Some(domain.trim_end_matches('.').to_ascii_lowercase())
}

impl Witness {
    fn head_is_over(&mut self) {
        self.is_inside = true;
        let head = std::mem::take(&mut self.head);
        let fields = fields(&head);
        let froms = fields.iter().filter(|field| name_of(field) == "from");
        let envelope = mime::scan(&head[..]).ok().and_then(|part| part.envelope);
        let envelope = envelope.unwrap_or_default();
        self.from = envelope
            .from
            .iter()
            .filter_map(|one| domain_of(&one.address))
            .collect();
        if froms.count() != 1 {
            self.from.clear();
        }
        self.from.dedup();
        self.signatures = Signature::all(&fields);
        let open = |form| {
            let mut wanted = self.signatures.iter();
            wanted.any(|one| one.body == form).then(|| Body::new(form))
        };
        (self.simple, self.relaxed) = (open(Form::Simple), open(Form::Relaxed));
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        if self.is_inside {
            for body in [&mut self.simple, &mut self.relaxed].into_iter().flatten() {
                body.feed(bytes);
            }
            return;
        }
        self.head.extend_from_slice(bytes);
        let found = self.head[self.looked..]
            .windows(4)
            .position(|four| four == b"\r\n\r\n");
        match found.map(|at| self.looked + at + 2) {
            Some(end) => {
                let rest = self.head.split_off(end);
                self.head_is_over();
                self.feed(&rest[2..]);
            }
            None if self.head.len() > LARGEST_HEAD => {
                self.head = Vec::new();
                self.is_inside = true;
            }
            None => self.looked = self.head.len().saturating_sub(3),
        }
    }

    pub fn end(mut self) -> Seen {
        if !self.is_inside {
            self.head_is_over();
        }
        let simple = self.simple.map(Body::end).unwrap_or_default();
        let relaxed = self.relaxed.map(Body::end).unwrap_or_default();
        let hashed = |form| match form {
            Form::Simple => simple,
            Form::Relaxed => relaxed,
        };
        let signatures = self.signatures.into_iter();
        Seen {
            from: (self.from.len() == 1).then(|| self.from.remove(0)),
            signatures: signatures
                .map(|one| {
                    let hash = hashed(one.body);
                    (one, hash)
                })
                .collect(),
        }
    }
}
