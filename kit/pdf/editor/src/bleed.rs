use pdf_pages::drawn;
use pdfcraft_cos::{Dict, Document, ObjRef, Object, SaveOptions, Stream, write_full};
use std::sync::Arc;

pub(crate) const LEAST: f64 = 2.0;
const WANTED: f64 = 3.0;
const POINTS: f64 = 72.0 / 25.4;
const UNDER: f64 = 1.0;
const SIDES: [i8; 3] = [-1, 0, 1];

type Sides = [f64; 4];

fn sides(document: &Document, page: &Dict, name: &str) -> Option<Sides> {
    let held = document.resolve(page.get(name.as_bytes())?);
    let held = held.as_array()?;
    let at = |place: usize| document.resolve(held.get(place)?).as_f64();
    let [a, b, c, d] = [at(0)?, at(1)?, at(2)?, at(3)?];
    Some([a.min(c), b.min(d), a.max(c), b.max(d)])
}

fn within(inner: Sides, outer: Sides) -> Sides {
    [
        inner[0].max(outer[0]),
        inner[1].max(outer[1]),
        inner[2].min(outer[2]),
        inner[3].min(outer[3]),
    ]
}

fn around(a: Sides, b: Sides) -> Sides {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

fn margin(trim: Sides, bleed: Sides) -> f64 {
    let all = [
        trim[0] - bleed[0],
        trim[1] - bleed[1],
        bleed[2] - trim[2],
        bleed[3] - trim[3],
    ];
    all.into_iter().fold(f64::INFINITY, f64::min)
}

fn array(held: Sides) -> Object {
    Object::Array(held.into_iter().map(Object::Real).collect())
}

fn part(document: &Document, held: &Dict, name: &str) -> Dict {
    let found = held
        .get(name.as_bytes())
        .and_then(|held| document.dict(held));
    found.map_or_else(Dict::new, |held| held.clone())
}

fn folded(side: i8, low: f64, high: f64) -> (f64, f64) {
    match side {
        -1 => (-1.0, 2.0f64.mul_add(low, UNDER)),
        1 => (-1.0, 2.0f64.mul_add(high, -UNDER)),
        _ => (1.0, 0.0),
    }
}

fn mirrors(name: &str, trim: Sides, bleed: Sides) -> String {
    let [left, low, right, top] = bleed;
    let mut out = format!(
        "/Artifact BMC\nq\n{left:.4} {low:.4} {:.4} {:.4} re W n\n",
        right - left,
        top - low
    );
    for across in SIDES {
        for up in SIDES {
            if (across, up) == (0, 0) {
                continue;
            }
            let (wide, x) = folded(across, trim[0], trim[2]);
            let (tall, y) = folded(up, trim[1], trim[3]);
            out.push_str(&format!(
                "q {wide} 0 0 {tall} {x:.4} {y:.4} cm /{name} Do Q\n"
            ));
        }
    }
    out.push_str("Q\nEMC\n");
    out
}

fn painted(document: &mut Document, page: &mut Dict, trim: Sides, bleed: Sides) -> Option<()> {
    let data = drawn(document, page)?.data().to_vec();
    let mut resources = part(document, page, "Resources");
    let mut form = Dict::new();
    form.set("Type", Object::name("XObject"));
    form.set("Subtype", Object::name("Form"));
    form.set("BBox", array(trim));
    form.set("Resources", Object::Dict(resources.clone()));
    let form = document.add(Object::Stream(Stream::flate(form, &data)));
    let mut drawings = part(document, &resources, "XObject");
    let mut free = (1..).map(|number| format!("Bleed{number}"));
    let name = free.find(|name| drawings.get(name.as_bytes()).is_none())?;
    drawings.set(name.clone(), Object::Ref(form));
    resources.set("XObject", Object::Dict(drawings));
    page.set("Resources", Object::Dict(resources));
    let edge = mirrors(&name, trim, bleed);
    let edge = document.add(Object::Stream(Stream::flate(Dict::new(), edge.as_bytes())));
    let held = page.get(b"Contents")?.clone();
    let own = match &*document.resolve(&held) {
        Object::Array(parts) => parts.clone(),
        _ => vec![held],
    };
    let all = std::iter::once(Object::Ref(edge)).chain(own).collect();
    page.set("Contents", Object::Array(all));
    Some(())
}

fn widened(document: &mut Document, mut page: Dict) -> Option<Dict> {
    let media = sides(document, &page, "MediaBox")?;
    let seen = sides(document, &page, "CropBox").map_or(media, |held| within(held, media));
    let trim = sides(document, &page, "TrimBox");
    let unit = page
        .get(b"UserUnit")
        .and_then(|held| document.resolve(held).as_f64());
    let millimetre = POINTS / unit.filter(|unit| *unit > 0.0).unwrap_or(1.0);
    let bleed = sides(document, &page, "BleedBox").map_or(seen, |held| within(held, media));
    if trim.is_some_and(|trim| margin(trim, bleed) >= LEAST * millimetre) {
        return None;
    }
    let trim = trim.map_or(seen, |trim| within(trim, media));
    let by = WANTED * millimetre;
    let bleed = [trim[0] - by, trim[1] - by, trim[2] + by, trim[3] + by];
    if page.get(b"Contents").is_some() {
        painted(document, &mut page, trim, bleed)?;
    }
    page.set("MediaBox", array(around(media, bleed)));
    page.set("BleedBox", array(bleed));
    page.set("TrimBox", array(trim));
    page.remove(b"CropBox");
    Some(page)
}

pub(crate) fn with_bleed(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let bytes = Arc::new(bytes);
    let mut document = Document::open(bytes.clone()).map_err(|error| error.to_string())?;
    if document.security().is_some() {
        return Err("locked: a protected file gets no bleed".into());
    }
    let mut any = false;
    for page in pdfcraft_model::pages(&document) {
        let at: ObjRef = page.obj;
        if let Some(page) = widened(&mut document, page.dict) {
            document.set(at, Object::Dict(page));
            any = true;
        }
    }
    if !any {
        return Ok(Arc::unwrap_or_clone(bytes));
    }
    write_full(&document, &SaveOptions::default()).map_err(|error| error.to_string())
}
