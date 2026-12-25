use std::sync::Arc;

use wordcraft_engine::doc::section::{HeaderSet, SectionProps};
use wordcraft_engine::doc::{Block, CharProps, Document, InlineObject, Paragraph};

use crate::drawn::pictured;
use crate::frames::framed;
use crate::measures::measured;

type Write<'a> = dyn Fn(&Document) -> Result<Vec<u8>, String> + 'a;

const MARK: &str = "officeedge7f3a";
const FIELD: &str = "officefield7f3a";
const COUNTED: &[&str] = &["PAGE", "NUMPAGES", "SECTIONPAGES"];
const SECTION: &str = "\\sectd";
const START: &str = "\\pard";
const END: &str = "\\par";

struct Edge {
    section: usize,
    word: &'static str,
}

struct Edges {
    document: Document,
    edges: Vec<Edge>,
    facing: bool,
}

fn sections(document: &Document) -> Vec<SectionProps> {
    let ended = document
        .body
        .iter()
        .filter_map(|block| block.as_para()?.section.as_deref().cloned());
    ended.chain([document.last_section.clone()]).collect()
}

fn named(set: &HeaderSet, facing: bool, words: [&'static str; 4]) -> Vec<(u32, &'static str)> {
    let [every, odd, even, first] = words;
    let usual = if facing { odd } else { every };
    [
        (set.default, usual),
        (set.even.filter(|_| facing), even),
        (set.first, first),
    ]
    .into_iter()
    .filter_map(|(part, word)| part.map(|part| (part, word)))
    .collect()
}

fn counting(block: &Arc<Block>) -> Arc<Block> {
    let mut block = Arc::clone(block);
    if let Block::Para(paragraph) = Arc::make_mut(&mut block) {
        for object in &mut paragraph.objects {
            let InlineObject::Field { instr, result, .. } = object else {
                continue;
            };
            let name = instr.split_whitespace().next().unwrap_or_default();
            if let Some(at) = COUNTED.iter().position(|one| *one == name) {
                *result = format!("{FIELD}{at}");
            }
        }
    }
    block
}

pub(crate) fn mark(name: &str, index: usize) -> Arc<Block> {
    let text = format!("{name}{index}.");
    Arc::new(Block::Para(Paragraph::with_text(
        &text,
        CharProps::default(),
    )))
}

fn beside(document: &Document) -> Option<Edges> {
    let facing = document.settings.even_odd_headers;
    let mut out = document.clone();
    let mut edges = Vec::new();
    for (section, props) in sections(document).iter().enumerate() {
        let heads = ["\\header", "\\headerr", "\\headerl", "\\headerf"];
        let feet = ["\\footer", "\\footerr", "\\footerl", "\\footerf"];
        let mut parts = named(&props.headers, facing, heads);
        parts.extend(named(&props.footers, facing, feet));
        for (part, word) in parts {
            let Some(part) = document.parts.get(&part) else {
                continue;
            };
            out.body.push(mark(MARK, edges.len()));
            out.body.extend(part.blocks.iter().map(counting));
            edges.push(Edge { section, word });
        }
    }
    out.body.push(mark(MARK, edges.len()));
    (!edges.is_empty()).then_some(Edges {
        document: out,
        edges,
        facing,
    })
}

pub(crate) fn cut(text: &str, name: &str, index: usize) -> Option<(usize, usize)> {
    let at = text.find(&format!("{name}{index}."))?;
    let from = text.get(..at)?.rfind(START)?;
    let to = at + text.get(at..)?.find(END)? + END.len();
    Some((from, to))
}

impl Edges {
    fn placed(&self, text: &str) -> Option<String> {
        let cuts: Vec<_> = (0..=self.edges.len())
            .map(|index| cut(text, MARK, index))
            .collect::<Option<_>>()?;
        let (body, rest) = (text.get(..cuts.first()?.0)?, text.get(cuts.last()?.1..)?);
        let mut starts: Vec<_> = body.match_indices(SECTION).map(|(at, _)| at).collect();
        let mut out = body.get(..*starts.first()?)?.to_owned();
        if self.facing {
            out.push_str("\\facingp");
        }
        starts.push(body.len());
        for (section, pair) in starts.windows(2).enumerate() {
            let [from, to] = pair else { return None };
            let (words, content) = body.get(*from..*to)?.split_once('\n')?;
            out.push_str(words);
            for (index, edge) in self.edges.iter().enumerate() {
                if edge.section != section {
                    continue;
                }
                let inner = text.get(cuts.get(index)?.1..cuts.get(index + 1)?.0)?;
                out.push_str(&format!("\n{{{}{}}}", edge.word, inner.trim_end()));
            }
            out.push('\n');
            out.push_str(content);
        }
        out.push_str(rest.trim_start_matches('\n'));
        for (at, name) in COUNTED.iter().enumerate() {
            let field = format!("{{\\field{{\\*\\fldinst {name}}}{{\\fldrslt 1}}}}");
            out = out.replace(&format!("{FIELD}{at}"), &field);
        }
        Some(out)
    }
}

pub(crate) fn whole(document: &Document, write: &Write<'_>) -> Result<Option<String>, String> {
    let drawn = pictured(document);
    let measures = measured(drawn.as_ref().unwrap_or(document));
    let document = &measures.document;
    let frames = framed(document);
    let document = frames.as_ref().map_or(document, |frames| &frames.document);
    let edges = beside(document);
    let document = edges.as_ref().map_or(document, |edges| &edges.document);
    let written = write(document)?;
    let mut text = Some(String::from_utf8_lossy(&written).into_owned());
    if let Some(edges) = &edges {
        text = text.and_then(|text| edges.placed(&text));
    }
    if let Some(frames) = &frames {
        text = text.and_then(|text| frames.set_in(&text));
    }
    Ok(text.and_then(|text| measures.set_in(&text)))
}
