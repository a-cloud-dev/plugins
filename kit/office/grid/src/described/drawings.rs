use std::collections::BTreeMap;

use gridcraft_engine::model::{Sheet, Workbook};
use office_bridge::Package;

use super::prefix::ours;
use super::{Kind, Said, said, say};
use crate::cropped::{attribute, target};
use crate::sparks::parts::{escaped, plain, sheets};

const ANCHORS: [&str; 3] = ["twoCellAnchor", "oneCellAnchor", "absoluteAnchor"];
const TAG: &str = "<xdr:cNvPr ";
const TAG_END: &str = "</xdr:cNvPr>";
const GROUP: &str = "<xdr:grpSp";
const SOURCE: &str = "gridcraft:latex:";
const ORNAMENT: &str = "<a:extLst xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:ext uri=\"{C183D7F6-B498-43B3-948B-1728B52AA6E4}\"><adec:decorative xmlns:adec=\"http://schemas.microsoft.com/office/drawing/2017/decorative\" val=\"1\"/></a:ext></a:extLst>";
const KINDS: [(&str, Kind); 4] = [
    ("<xdr:pic", Kind::Image),
    ("<xdr:graphicFrame", Kind::Chart),
    ("<xdr:sp", Kind::Shape),
    ("<xdr:cxnSp", Kind::Shape),
];

struct Drawn<'a> {
    kind: Kind,
    cell: (u32, u32),
    start: usize,
    end: usize,
    tag: &'a str,
    inside: &'a str,
}

fn number(text: &str, name: &str) -> Option<u32> {
    let (_, rest) = text.split_once(&format!("<xdr:{name}>"))?;
    rest.split('<').next()?.trim().parse().ok()
}

fn element(text: &str, tag: &str) -> Option<usize> {
    let mut all = text.match_indices(tag);
    let is_whole = |rest: &str| rest.starts_with(|sign: char| sign == '>' || sign.is_whitespace());
    all.find_map(|(at, _)| is_whole(&text[at + tag.len()..]).then_some(at))
}

fn drawn(text: &str, from: usize, to: usize) -> Option<Drawn<'_>> {
    let part = &text[from..to];
    if element(part, GROUP).is_some() {
        return None;
    }
    let first = KINDS
        .iter()
        .filter_map(|(tag, kind)| Some((element(part, tag)?, *kind)));
    let (_, kind) = first.min_by_key(|(at, _)| *at)?;
    let start = part.find(TAG)?;
    let mut end = start + part[start..].find('>')? + 1;
    let tag = &part[start..end];
    let mut inside = "";
    if !tag.ends_with("/>") {
        let close = part[end..].find(TAG_END)?;
        inside = &part[end..end + close];
        end += close + TAG_END.len();
    }
    Some(Drawn {
        kind,
        cell: (number(part, "row")?, number(part, "col")?),
        start: from + start,
        end: from + end,
        tag: tag.trim_end_matches(['/', '>']),
        inside,
    })
}

fn all(text: &str) -> Vec<Drawn<'_>> {
    let starts = text.match_indices("<xdr:").map(|(at, _)| at);
    let is_anchor = |at: &usize| {
        let rest = &text[at + "<xdr:".len()..];
        ANCHORS.iter().any(|name| rest.starts_with(name))
    };
    let starts: Vec<usize> = starts.filter(is_anchor).collect();
    let ends = starts.iter().skip(1).copied().chain([text.len()]);
    let pairs = starts.iter().copied().zip(ends);
    pairs
        .filter_map(|(from, to)| drawn(text, from, to))
        .collect()
}

fn ids(sheet: &Sheet, drawn: &[Drawn<'_>]) -> Vec<Option<u32>> {
    let charts = sheet
        .charts
        .iter()
        .map(|one| (Kind::Chart, one.id, one.anchor.cell));
    let images = sheet
        .images
        .iter()
        .map(|one| (Kind::Image, one.id, one.anchor.cell));
    let shapes = sheet
        .shapes
        .iter()
        .map(|one| (Kind::Shape, one.id, one.anchor.cell));
    let mut free: Vec<_> = charts.chain(images).chain(shapes).collect();
    let one = |drawn: &Drawn<'_>| {
        let is_it = |(kind, _, cell): &(Kind, u32, _)| {
            let cell: &gridcraft_engine::core::CellRef = cell;
            *kind == drawn.kind && (cell.row, cell.col) == drawn.cell
        };
        let at = free.iter().position(is_it)?;
        Some(free.remove(at).1)
    };
    drawn.iter().map(one).collect()
}

fn read(drawn: &Drawn<'_>) -> Option<Said> {
    let text = attribute(drawn.tag, "descr").map_or("", |(_, text)| text);
    let ornament = drawn.inside.split_once(":decorative");
    let value = ornament.and_then(|(_, rest)| attribute(rest.split('>').next()?, "val"));
    let said = Said {
        text: plain(text),
        decorative: value.is_some_and(|(_, value)| value != "0" && value != "false"),
    };
    (!text.starts_with(SOURCE) && !said.is_empty()).then_some(said)
}

fn parts(package: &mut Package) -> Option<Vec<(String, String, String)>> {
    let all = sheets(package)?.into_iter();
    let mut read = |name: &str| String::from_utf8(package.read(name)?).ok();
    let of_sheet = all.filter_map(|(name, part)| {
        let links = read(&(part.replacen("/worksheets/", "/worksheets/_rels/", 1) + ".rels"))?;
        let mut links_of_it = links.split("<Relationship").skip(1);
        let link = links_of_it.find(|link| {
            attribute(link, "Type").is_some_and(|(_, kind)| kind.ends_with("/drawing"))
        })?;
        let drawing = target(&links, attribute(link, "Id")?.1)?;
        let text = read(&drawing)?;
        Some((name, drawing, text))
    });
    Some(of_sheet.collect())
}

pub(crate) fn taken(book: &mut Workbook, bytes: &[u8]) {
    let parts = Package::open(bytes).and_then(|mut package| parts(&mut package));
    for (name, _, text) in parts.unwrap_or_default() {
        let Some(at) = book.sheet_index(&name) else {
            continue;
        };
        let text = ours(&text);
        let drawn = all(&text);
        let Some(ids) = book.sheet(at).map(|sheet| ids(sheet, &drawn)) else {
            continue;
        };
        for (drawn, id) in drawn.iter().zip(ids) {
            if let (Some(id), Some(said)) = (id, read(drawn)) {
                say(book, at, drawn.kind, id, said);
            }
        }
    }
}

fn written(drawn: &Drawn<'_>, said: &Said) -> String {
    let mut tag = drawn.tag.trim_end().to_owned();
    if let Some((at, old)) = attribute(&tag, "descr") {
        let end = at + old.len() + 1;
        let start = tag[..at].rfind("descr").unwrap_or(at);
        tag.replace_range(start..end, "");
    }
    let text = if said.text.is_empty() {
        String::new()
    } else {
        format!(" descr=\"{}\"", escaped(&said.text))
    };
    let inside = if said.decorative {
        ORNAMENT
    } else {
        drawn.inside
    };
    if inside.is_empty() {
        format!("{tag}{text}/>")
    } else {
        format!("{tag}{text}>{inside}{TAG_END}")
    }
}

fn with(book: &Workbook, sheet: &Sheet, text: &str) -> String {
    let drawn = all(text);
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for (drawn, id) in drawn.iter().zip(ids(sheet, &drawn)) {
        let is_source =
            attribute(drawn.tag, "descr").is_some_and(|(_, old)| old.starts_with(SOURCE));
        let id = id.filter(|_| !is_source);
        let said = id.map(|id| said(book, sheet, drawn.kind, id));
        let Some(said) = said.filter(|said| !said.is_empty()) else {
            continue;
        };
        out.push_str(&text[from..drawn.start]);
        out.push_str(&written(drawn, &said));
        from = drawn.end;
    }
    out.push_str(&text[from..]);
    out
}

pub(crate) fn back_in(book: &Workbook, saved: Vec<u8>) -> Vec<u8> {
    let put = || {
        let mut package = Package::open(&saved)?;
        let mut changed = BTreeMap::new();
        for (name, part, text) in parts(&mut package)? {
            let sheet = book.sheet(book.sheet_index(&name)?)?;
            changed.insert(part, with(book, sheet, &text).into_bytes());
        }
        package.with(&changed)
    };
    put().unwrap_or(saved)
}
