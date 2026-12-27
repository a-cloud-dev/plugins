use super::command::{Section, SectionSpec};
use crate::mime::Part;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub start: u64,
    pub end: u64,
}

impl Range {
    pub fn size(self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    pub fn part(self, partial: Option<(u64, u64)>) -> Self {
        let Some((start, length)) = partial else {
            return self;
        };
        let start = self.start.saturating_add(start).min(self.end);
        let end = start.saturating_add(length).min(self.end);
        Self { start, end }
    }
}

fn inner(part: &Part) -> Option<&Part> {
    match part.kind == "message/rfc822" {
        true => part.parts.first(),
        false => None,
    }
}

pub fn locate<'a>(root: &'a Part, path: &[u32]) -> Option<&'a Part> {
    let mut found = root;
    for number in path {
        found = inner(found).unwrap_or(found);
        let index = usize::try_from(*number).ok()?.checked_sub(1)?;
        found = match found.is_multipart() {
            true => found.parts.get(index)?,
            false if index == 0 => found,
            false => return None,
        };
    }
    Some(found)
}

pub fn range(root: &Part, size: u64, section: &Section) -> Option<Range> {
    let part = locate(root, &section.path)?;
    let within = inner(part).unwrap_or(part);
    let (start, end) = match &section.spec {
        None if section.path.is_empty() => (0, size),
        None => (part.body, part.end),
        Some(SectionSpec::Mime) => (part.head, part.body),
        Some(SectionSpec::Header | SectionSpec::HeaderFields { .. }) => (within.head, within.body),
        Some(SectionSpec::Text) => (within.body, within.end),
    };
    Some(Range { start, end })
}

pub fn fields(head: &[u8], names: &[String], exclude: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut is_kept = false;
    for line in head.split_inclusive(|byte| *byte == b'\n') {
        if line.trim_ascii().is_empty() {
            break;
        }
        if !matches!(line.first(), Some(b' ' | b'\t')) {
            let name = line.split(|byte| *byte == b':').next().unwrap_or_default();
            let name = String::from_utf8_lossy(name.trim_ascii());
            let is_listed = names.iter().any(|one| one.eq_ignore_ascii_case(&name));
            is_kept = is_listed != exclude;
        }
        if is_kept {
            out.extend_from_slice(line);
        }
    }
    out.extend_from_slice(b"\r\n");
    out
}

pub fn label(section: &Section) -> String {
    let mut parts: Vec<String> = section.path.iter().map(u32::to_string).collect();
    parts.extend(section.spec.as_ref().map(|spec| match spec {
        SectionSpec::Header => "HEADER".to_owned(),
        SectionSpec::Text => "TEXT".to_owned(),
        SectionSpec::Mime => "MIME".to_owned(),
        SectionSpec::HeaderFields { names, exclude } => {
            let not = if *exclude { ".NOT" } else { "" };
            format!("HEADER.FIELDS{not} ({})", names.join(" "))
        }
    }));
    parts.join(".")
}
