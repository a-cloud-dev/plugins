use crate::desk::Desk;
use pdfcraft_content::{Op, Pieces};
use pdfcraft_cos::{DecodeBudget, Dict, Document, Object, SaveOptions, Stream, write_full};
use pdfcraft_engine::{Edit, RangeStyle, TextBlock, TextLine};
use std::ops::Range;
use std::sync::Arc;

const SMALLER: f64 = 0.9;
const LEAST: f64 = 0.05;
const MOST: f64 = 0.7;
const WORD: f64 = 0.0007;
const LETTER: f64 = 0.000_03;
const UNLIKE: f64 = 0.012;
const PLACING: [&str; 5] = ["Td", "TD", "Tm", "T*", "ET"];
const SHOWING: [&str; 4] = ["Tj", "TJ", "'", "\""];

struct Raised {
    line: usize,
    op: usize,
    size: f64,
    up: f64,
    kept: bool,
}

fn found(held: &TextBlock, lines: &[TextLine]) -> Vec<Raised> {
    let mut all = Vec::new();
    for row in &held.rows {
        let runs = row.iter().filter_map(|at| Some((*at, lines.get(*at)?)));
        let runs: Vec<(usize, &TextLine)> = runs.collect();
        let largest = runs
            .iter()
            .max_by(|(_, a), (_, b)| a.size.total_cmp(&b.size));
        let Some((_, main)) = largest else { continue };
        let level = main.origin_baseline() - main.rise();
        for (line, run) in &runs {
            let up = run.origin_baseline() - level;
            let far = up.abs() / main.size.max(1.0);
            if run.size < main.size * SMALLER && (LEAST..MOST).contains(&far) {
                all.push(Raised {
                    line: *line,
                    op: run.first_paint_pos().1,
                    size: run.size,
                    up,
                    kept: run.rise() != 0.0,
                });
            }
        }
    }
    all
}

fn is_one_of(op: &Op, names: &[&str]) -> bool {
    names.iter().any(|name| op.is(name))
}

fn added(ops: &[Op], raised: &Raised) -> Option<[(usize, String); 2]> {
    let shown = ops
        .get(raised.op)
        .filter(|op| is_one_of(op, &SHOWING[..2]))?;
    let before = ops.get(..raised.op)?.iter().rev();
    let placed = before
        .clone()
        .find(|op| is_one_of(op, &PLACING) || is_one_of(op, &SHOWING))?;
    if !is_one_of(placed, &PLACING[..4]) {
        return None;
    }
    let set = before.clone().find(|op| op.is("Tf"))?;
    let set = set.operands.last()?.as_f64()?;
    let own = before.clone().find(|op| op.is("Ts"));
    if own.is_some_and(|op| op.num(0) != Some(0.0)) {
        return None;
    }
    let after = ops.iter().skip(raised.op);
    let mut after = after.filter(|op| is_one_of(op, &PLACING) || is_one_of(op, &SHOWING[2..]));
    let end = after.next().filter(|op| is_one_of(op, &PLACING))?;
    let up = raised.up * set / raised.size;
    Some([
        (shown.span.start, format!("\n0 {:.4} Td {up:.4} Ts\n", -up)),
        (end.span.start, format!("\n0 Ts 0 {up:.4} Td\n")),
    ])
}

fn drawn(document: &Document, page: &Dict) -> Option<Pieces> {
    let held = page.get(b"Contents")?;
    let parts = DecodeBudget::page().decode_contents(document, held);
    let parts: Result<Vec<Vec<u8>>, _> = parts.into_iter().collect();
    Some(Pieces::join(&parts.ok()?))
}

fn has_layers(document: &Document, page: &Dict) -> bool {
    let held = page
        .get(b"Resources")
        .and_then(|held| document.dict(held))
        .and_then(|held| document.dict(held.get(b"Properties")?));
    held.is_some_and(|held| held.iter().next().is_some())
}

fn alone(display: Arc<Vec<u8>>, page: usize, raised: &[Raised]) -> Option<Vec<u8>> {
    let mut document = Document::open(display).ok()?;
    if document.security().is_some() {
        return None;
    }
    let held = pdfcraft_model::pages(&document).into_iter().nth(page)?;
    if has_layers(&document, &held.dict) {
        return None;
    }
    let pieces = drawn(&document, &held.dict)?;
    let ops = pieces.parse().ops;
    let mut places: Vec<(usize, String)> = raised
        .iter()
        .filter_map(|raised| added(&ops, raised))
        .flatten()
        .collect();
    if places.is_empty() {
        return None;
    }
    places.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut data = pieces.data().to_vec();
    for (at, text) in places {
        data.splice(at..at, text.into_bytes());
    }
    let content = document.add(Object::Stream(Stream::flate(Dict::new(), &data)));
    let mut sheet = held.dict;
    sheet.set("Contents", Object::Ref(content));
    sheet.remove(b"Annots");
    sheet.remove(b"StructParents");
    let mut root = Dict::new();
    root.set("Type", Object::name("Pages"));
    root.set("Count", Object::Int(1));
    root.set("Kids", Object::Array(vec![Object::Ref(held.obj)]));
    let root = document.add(Object::Dict(root));
    sheet.set("Parent", Object::Ref(root));
    document.set(held.obj, Object::Dict(sheet));
    let mut catalog = Dict::new();
    catalog.set("Type", Object::name("Catalog"));
    catalog.set("Pages", Object::Ref(root));
    let catalog = document.add(Object::Dict(catalog));
    document.trailer_mut().set("Root", Object::Ref(catalog));
    write_full(&document, &SaveOptions::default()).ok()
}

fn spaced(range: Range<usize>, wide: f64) -> RangeStyle {
    RangeStyle {
        range,
        family: None,
        resource: None,
        size: None,
        color: None,
        underline: None,
        char_spacing: Some(wide),
        scale: None,
    }
}

fn torn(
    pair: &[(Range<usize>, usize)],
    lines: &[TextLine],
    text: &str,
) -> Option<(Range<usize>, f64)> {
    let [(span, line), (rest, next)] = pair else {
        return None;
    };
    let (line, next) = (lines.get(*line)?, lines.get(*next)?);
    let last = text.get(span.clone())?.chars().next_back()?;
    let after = text.get(span.end..)?.chars().next()?;
    let alike = (line.size - next.size).abs() < 0.01 && line.rise() == next.rise();
    let inside = !last.is_whitespace() && !after.is_whitespace();
    let word = text.get(rest.clone())?;
    let end = word.find(char::is_whitespace).unwrap_or(word.len());
    (alike && inside).then(|| (rest.start..rest.start + end, line.size + UNLIKE))
}

fn texts(document: &pdfcraft_engine::Document, page: usize) -> Vec<String> {
    let blocks = document.text_blocks(page);
    blocks.into_iter().map(|held| held.editor_text).collect()
}

impl Desk {
    fn raising(&self, page: usize, raised: &[Raised]) -> Result<Option<Edit>, String> {
        let document = self.document()?;
        let sheet = alone(document.display.clone(), page, raised);
        Ok(sheet.map(|bytes| Edit::ReplacePages {
            pages: vec![page],
            name: "page.pdf".into(),
            bytes: Arc::new(bytes),
            src_pages: vec![0],
        }))
    }

    pub(crate) fn nudged(
        &self,
        page: usize,
        block: usize,
        text: &str,
        step: u8,
    ) -> Result<Vec<RangeStyle>, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let Some(held) = blocks.get(block) else {
            return Ok(Vec::new());
        };
        let lines = document.text_lines(page);
        let raised = found(held, &lines);
        let is_low = |line: usize| {
            let own = raised.iter().find(|raised| raised.line == line);
            own.is_some_and(|raised| raised.up < 0.0)
        };
        let spans = held.edited_spans(text);
        let torn: Vec<(Range<usize>, f64)> = spans
            .windows(2)
            .filter_map(|pair| torn(pair, &lines, text))
            .collect();
        let word = text.find(' ').map_or(0, |gap| gap + 1);
        let word = torn.first().map_or(word, |(at, _)| word.min(at.start));
        let mut out = vec![spaced(0..word, WORD * f64::from(step))];
        for (at, (span, line)) in spans.iter().enumerate() {
            let next = spans.get(at + 1).is_some_and(|(_, next)| is_low(*next));
            if is_low(*line) || next {
                out.push(spaced(
                    span.start.max(word)..span.end,
                    LETTER * f64::from(step),
                ));
            }
        }
        out.extend(torn.into_iter().map(|(at, size)| RangeStyle {
            size: Some(size),
            char_spacing: None,
            ..spaced(at, 0.0)
        }));
        out.retain(|style| !style.range.is_empty());
        Ok(out)
    }

    pub(crate) fn raise_first(&mut self, page: usize, block: usize) -> Result<bool, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let held = blocks.get(block).filter(|held| held.rotation.abs() < 0.5);
        let mut raised = held.map_or_else(Vec::new, |held| found(held, &document.text_lines(page)));
        let lowered = raised.iter().any(|raised| raised.up < 0.0);
        raised.retain(|raised| !raised.kept);
        if raised.is_empty() {
            return Ok(lowered);
        }
        let Some(edit) = self.raising(page, &raised)? else {
            return Ok(lowered);
        };
        let before = texts(self.document()?, page);
        if self.apply(edit.clone()).is_ok() {
            let same = texts(self.document()?, page) == before;
            self.back()?;
            self.first = same.then_some(edit);
        }
        Ok(lowered)
    }
}
