#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relationship {
    pub id: String,
    pub kind: String,
    pub target: String,
    pub external: bool,
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag.get(start..)?.find('"')? + start;
    tag.get(start..end).map(unescape)
}

fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn parse(xml: &str) -> Vec<Relationship> {
    xml.split("<Relationship ")
        .skip(1)
        .filter_map(|chunk| {
            let tag = chunk.get(..chunk.find('>')?)?;
            Some(Relationship {
                id: attribute(tag, "Id")?,
                kind: attribute(tag, "Type")?,
                target: attribute(tag, "Target")?,
                external: attribute(tag, "TargetMode").is_some_and(|m| m == "External"),
            })
        })
        .collect()
}

pub fn render(rels: &[Relationship]) -> String {
    let body: String = rels
        .iter()
        .map(|r| {
            let mode = if r.external {
                " TargetMode=\"External\""
            } else {
                ""
            };
            format!(
                "<Relationship Id=\"{}\" Type=\"{}\" Target=\"{}\"{mode}/>",
                escape(&r.id),
                escape(&r.kind),
                escape(&r.target)
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{body}</Relationships>"
    )
}

pub fn resolve(source: &str, target: &str) -> String {
    let mut parts: Vec<&str> = if let Some(rooted) = target.strip_prefix('/') {
        rooted.split('/').collect()
    } else {
        let dir = source.rsplit_once('/').map_or("", |(d, _)| d);
        dir.split('/')
            .filter(|p| !p.is_empty())
            .chain(target.split('/'))
            .collect()
    };
    let mut out: Vec<&str> = Vec::new();
    for part in parts.drain(..) {
        match part {
            "." | "" => {}
            ".." => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out.join("/")
}

pub fn source_of(rels_part: &str) -> String {
    let (dir, file) = rels_part.rsplit_once('/').unwrap_or(("", rels_part));
    let base = dir
        .strip_suffix("_rels")
        .unwrap_or(dir)
        .trim_end_matches('/');
    let name = file.strip_suffix(".rels").unwrap_or(file);
    if base.is_empty() {
        name.to_string()
    } else {
        format!("{base}/{name}")
    }
}

pub type Pairs = Vec<(String, String)>;

pub fn types(xml: &str) -> (Pairs, Pairs) {
    let pick = |tag_name: &str, key: &str| -> Pairs {
        xml.split(&format!("<{tag_name} "))
            .skip(1)
            .filter_map(|chunk| {
                let tag = chunk.get(..chunk.find('>')?)?;
                Some((attribute(tag, key)?, attribute(tag, "ContentType")?))
            })
            .collect()
    };
    (pick("Default", "Extension"), pick("Override", "PartName"))
}
