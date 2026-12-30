use super::scan::Part;

const LONGEST_NAME: usize = 236;
const LONGEST_END: usize = 20;

#[derive(Default)]
pub struct Bodies<'a> {
    pub plain: Vec<&'a Part>,
    pub html: Vec<&'a Part>,
    pub files: Vec<&'a Part>,
}

fn is_text(part: &Part) -> bool {
    matches!(part.kind.as_str(), "text/plain" | "text/html")
}

fn is_picture(part: &Part) -> bool {
    ["image/", "audio/", "video/"]
        .iter()
        .any(|kind| part.kind.starts_with(kind))
}

impl<'a> Bodies<'a> {
    fn both(&mut self, part: &'a Part) {
        self.plain.push(part);
        self.html.push(part);
    }

    fn leaf(&mut self, part: &'a Part, within: &str, index: usize) {
        let is_shown = !part.is_placed("attachment")
            && (is_text(part) || is_picture(part))
            && (index == 0
                || within != "multipart/related" && (is_picture(part) || part.name.is_none()));
        if !is_shown {
            self.files.push(part);
        } else if within != "multipart/alternative" {
            self.both(part);
            if is_picture(part) {
                self.files.push(part);
            }
        } else if part.kind == "text/plain" {
            self.plain.push(part);
        } else if part.kind == "text/html" {
            self.html.push(part);
        } else {
            self.files.push(part);
        }
    }

    fn many(&mut self, parts: &'a [Part], within: &str) {
        let (plain, html) = (self.plain.len(), self.html.len());
        for (index, part) in parts.iter().enumerate() {
            if part.is_multipart() {
                self.many(&part.parts, &part.kind);
            } else {
                self.leaf(part, within, index);
            }
        }
        if within != "multipart/alternative" {
            return;
        }
        if plain == self.plain.len() && html < self.html.len() {
            self.plain.extend_from_slice(&self.html[html..]);
        } else if html == self.html.len() && plain < self.plain.len() {
            self.html.extend_from_slice(&self.plain[plain..]);
        }
    }
}

const LONGEST_SUBJECT: usize = 80;
pub const INVITATION: &str = "invitation.ics";

pub fn bodies(root: &Part) -> Bodies<'_> {
    let mut found = Bodies::default();
    if root.is_multipart() {
        found.many(&root.parts, &root.kind);
    } else {
        found.leaf(root, "", 0);
    }
    found
}

pub fn is_calendar_file(kind: &str, name: &str) -> bool {
    kind == "application/ics" || name.to_lowercase().ends_with(".ics")
}

pub fn is_twin(part: &Part, files: &[&Part]) -> bool {
    let is_file =
        |one: &&Part| is_calendar_file(&one.kind, one.name.as_deref().unwrap_or_default());
    part.kind == "text/calendar" && !is_file(&part) && files.iter().any(is_file)
}

fn subject_inside(part: &Part) -> Option<String> {
    let inside = part
        .parts
        .first()
        .filter(|_| part.kind == "message/rfc822")?;
    let subject = &inside.envelope.as_ref()?.subject;
    let subject = subject.replace(['/', '\\', ':'], " ");
    let subject: String = subject.chars().take(LONGEST_SUBJECT).collect();
    let subject = subject.trim_matches(['.', ' ']);
    (!subject.is_empty()).then(|| format!("{subject}.eml"))
}

pub fn cut(text: &str, most: usize) -> &str {
    let ends = text.char_indices().map(|(at, c)| at + c.len_utf8());
    &text[..ends.take_while(|end| *end <= most).last().unwrap_or(0)]
}

pub fn fitting(name: &str, most: usize) -> (&str, &str) {
    let (stem, end) = match name.rfind('.') {
        Some(dot) if dot > 0 && name.len() - dot <= LONGEST_END => name.split_at(dot),
        _ => (name, ""),
    };
    (cut(stem, most - end.len()).trim_end(), end)
}

pub fn file_name(index: usize, part: &Part) -> String {
    let name = super::clean(part.name.as_deref().unwrap_or_default(), LONGEST_NAME * 4);
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let (stem, end) = fitting(name.trim_matches(['.', ' ']), LONGEST_NAME);
    if !stem.is_empty() {
        return format!("{stem}{end}");
    }
    if let Some(name) = subject_inside(part) {
        return name;
    }
    let extension = match part.kind.as_str() {
        "text/calendar" => return INVITATION.to_owned(),
        "message/rfc822" => "eml",
        "text/plain" => "txt",
        kind => kind.rsplit('/').next().unwrap_or("bin"),
    };
    format!("attachment-{}.{extension}", index + 1)
}
