use crate::EditorError;
use crate::rels::{self, Relationship};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Write};

const CONTENT_TYPES: &str = "[Content_Types].xml";
const MAX_ENTRIES: usize = 20_000;
const MAX_PART_BYTES: u64 = 256 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

type Parts = BTreeMap<String, Vec<u8>>;

fn bad(message: impl std::fmt::Display) -> EditorError {
    EditorError::Save(message.to_string())
}

fn escapes(name: &str) -> bool {
    name.starts_with('/')
        || name.contains('\\')
        || name.contains(':')
        || name.split('/').any(|segment| segment == "..")
}

pub(crate) fn require_safe_names(bytes: &[u8]) -> Result<(), String> {
    let archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    for name in archive.file_names() {
        let name = name.map_err(|e| e.to_string())?;
        if escapes(&name) {
            return Err(format!("the part name {name:?} escapes the package"));
        }
    }
    Ok(())
}

fn read(bytes: &[u8]) -> Result<Parts, EditorError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
    if archive.len() > MAX_ENTRIES {
        return Err(bad("too many parts"));
    }
    let (mut parts, mut total) = (Parts::new(), 0u64);
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(bad)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(bad)?.into_owned();
        if escapes(&name) {
            return Err(bad(format!("the part name {name:?} escapes the package")));
        }
        let mut data = Vec::new();
        entry
            .take(MAX_PART_BYTES + 1)
            .read_to_end(&mut data)
            .map_err(bad)?;
        total += data.len() as u64;
        if data.len() as u64 > MAX_PART_BYTES || total > MAX_TOTAL_BYTES {
            return Err(bad("the package is too large"));
        }
        parts.insert(name, data);
    }
    Ok(parts)
}

fn write(parts: &Parts) -> Result<Vec<u8>, EditorError> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let first = parts.get_key_value(CONTENT_TYPES);
    for (name, data) in first
        .into_iter()
        .chain(parts.iter().filter(|(n, _)| n.as_str() != CONTENT_TYPES))
    {
        writer.start_file(name.as_str(), options).map_err(bad)?;
        writer.write_all(data).map_err(bad)?;
    }
    Ok(writer.finish().map_err(bad)?.into_inner())
}

fn is_rels(name: &str) -> bool {
    name.ends_with(".rels")
}

fn is_comments(name: &str) -> bool {
    name.starts_with("word/comments") && name.ends_with(".xml")
}

fn is_theme(name: &str) -> bool {
    name.contains("/theme/") && name.ends_with(".xml")
}

fn text(parts: &Parts, name: &str) -> String {
    parts
        .get(name)
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default()
}

fn fresh_id(taken: &BTreeSet<String>, wanted: &str) -> String {
    if !taken.contains(wanted) {
        return wanted.to_string();
    }
    (1..)
        .map(|n| format!("rIdKept{n}"))
        .find(|id| !taken.contains(id))
        .unwrap_or_default()
}

fn reconcile_rels(original: &Parts, out: &mut Parts, kept: &BTreeSet<String>) {
    for (name, data) in original.iter().filter(|(n, _)| is_rels(n)) {
        let source = rels::source_of(name);
        if !out.contains_key(name) && kept.contains(&source) {
            out.insert(name.clone(), data.clone());
            continue;
        }
        let wanted: Vec<Relationship> = rels::parse(&String::from_utf8_lossy(data))
            .into_iter()
            .filter(|r| !r.external && kept.contains(&rels::resolve(&source, &r.target)))
            .collect();
        if wanted.is_empty() || (!source.is_empty() && !out.contains_key(&source)) {
            continue;
        }
        let mut current = rels::parse(&text(out, name));
        let mut ids: BTreeSet<String> = current.iter().map(|r| r.id.clone()).collect();
        for rel in wanted {
            let target = rels::resolve(&source, &rel.target);
            if current
                .iter()
                .any(|c| !c.external && rels::resolve(&source, &c.target) == target)
            {
                continue;
            }
            let id = fresh_id(&ids, &rel.id);
            ids.insert(id.clone());
            current.push(Relationship { id, ..rel });
        }
        out.insert(name.clone(), rels::render(&current).into_bytes());
    }
}

fn extension(name: &str) -> &str {
    name.rsplit_once('.').map_or("", |(_, e)| e)
}

fn reconcile_types(
    original: &Parts,
    out: &mut Parts,
    kept: &BTreeSet<String>,
) -> Result<(), EditorError> {
    let (old_defaults, old_overrides) = rels::types(&text(original, CONTENT_TYPES));
    let mut xml = text(out, CONTENT_TYPES);
    let (new_defaults, new_overrides) = rels::types(&xml);
    let mut added = String::new();
    for name in kept.iter().filter(|n| !is_rels(n)) {
        let part = format!("/{name}");
        let covered = new_overrides.iter().any(|(p, _)| *p == part);
        let override_type = old_overrides
            .iter()
            .find(|(p, _)| *p == part)
            .map(|(_, t)| t);
        let default_type = old_defaults
            .iter()
            .find(|(e, _)| e == extension(name))
            .map(|(_, t)| t);
        let default_ok = new_defaults
            .iter()
            .any(|(e, t)| e == extension(name) && Some(t) == default_type);
        match (covered, override_type, default_ok) {
            (true, ..) => {}
            (false, Some(t), _) => added.push_str(&format!(
                "<Override PartName=\"{}\" ContentType=\"{}\"/>",
                rels::escape(&part),
                rels::escape(t)
            )),
            (false, None, false) => {
                if let Some(t) = default_type {
                    added.push_str(&format!(
                        "<Default Extension=\"{}\" ContentType=\"{}\"/>",
                        rels::escape(extension(name)),
                        rels::escape(t)
                    ));
                }
            }
            (false, None, true) => {}
        }
    }
    let end = xml
        .rfind("</Types>")
        .ok_or_else(|| bad("the content types part is damaged"))?;
    xml.insert_str(end, &added);
    out.insert(CONTENT_TYPES.to_string(), xml.into_bytes());
    Ok(())
}

pub fn merge_package(original: &[u8], produced: &[u8]) -> Result<Vec<u8>, EditorError> {
    let original = read(original)?;
    let mut out = read(produced)?;
    if !out.contains_key(CONTENT_TYPES) {
        return Err(bad("the produced package has no content types part"));
    }
    let mut kept = BTreeSet::new();
    for (name, data) in original
        .iter()
        .filter(|(n, _)| n.as_str() != CONTENT_TYPES && !is_rels(n))
    {
        let dropped_by_engine = !out.contains_key(name) && is_comments(name);
        if dropped_by_engine {
            continue;
        }
        if !out.contains_key(name) || is_theme(name) {
            out.insert(name.clone(), data.clone());
            kept.insert(name.clone());
        }
    }
    reconcile_rels(&original, &mut out, &kept);
    reconcile_types(&original, &mut out, &kept)?;
    write(&out)
}
