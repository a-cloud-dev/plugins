use acloud::serde_json::Value;

use super::Paper;
use crate::document::{UPLOAD, children, link_of};
use crate::markup::escape;
use crate::pixels;

const POINT: u32 = 12700;
const WIDEST: u32 = 460;
const FAR: [&str; 3] = ["https://", "http://", "mailto:"];

pub fn safe(text: &str) -> String {
    let allowed = |c: &char| !c.is_control() && !matches!(c, '\u{fffe}' | '\u{ffff}');
    escape(&text.chars().filter(allowed).collect::<String>())
}

pub fn run(look: &str, text: &str) -> String {
    let text = safe(text);
    format!("<w:r><w:rPr>{look}</w:rPr><w:t xml:space=\"preserve\">{text}</w:t></w:r>")
}

fn look_of(node: &Value, is_link: bool) -> String {
    let marks: Vec<&str> = node["marks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|mark| mark["type"].as_str())
        .collect();
    let mut look = if is_link {
        "<w:rStyle w:val=\"Hyperlink\"/>".to_owned()
    } else {
        String::new()
    };
    for (mark, shape) in [
        ("bold", "<w:b/>"),
        ("italic", "<w:i/>"),
        ("strike", "<w:strike/>"),
    ] {
        if marks.contains(&mark) {
            look.push_str(shape);
        }
    }
    if marks.contains(&"underline") {
        look.push_str("<w:u w:val=\"single\"/>");
    }
    for mark in ["superscript", "subscript"] {
        if marks.contains(&mark) {
            look.push_str(&format!("<w:vertAlign w:val=\"{mark}\"/>"));
        }
    }
    look
}

fn fill_of(colour: &str) -> &'static str {
    match colour {
        "green" => "DAFBE1",
        "red" => "FFEBE9",
        "yellow" | "amber" => "FFF8C5",
        "blue" => "DDF4FF",
        "purple" | "violet" => "FBEFFF",
        _ => "EAEEF2",
    }
}

impl Paper {
    fn styled(&mut self, node: &Value) -> String {
        let text = node["text"].as_str().unwrap_or_default();
        let far = link_of(node).filter(|href| FAR.iter().any(|start| href.starts_with(start)));
        let look = look_of(node, far.is_some());
        match far {
            Some(href) => {
                let id = self.relate("hyperlink", href, true);
                format!(
                    "<w:hyperlink r:id=\"r{id}\">{}</w:hyperlink>",
                    run(&look, text)
                )
            }
            None => run(&look, text),
        }
    }

    pub fn inline(&mut self, node: &Value) -> String {
        let attrs = &node["attrs"];
        let word = |name: &str| attrs[name].as_str().unwrap_or_default();
        match node["type"].as_str().unwrap_or_default() {
            "text" => self.styled(node),
            "mention" => run("", word("label")),
            "due" => run("", word("date")),
            "status" => {
                let fill = fill_of(word("color"));
                let look = format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/>");
                run(&look, &format!("\u{a0}{}\u{a0}", word("text")))
            }
            "hardBreak" => "<w:r><w:br/></w:r>".to_owned(),
            "image" => self
                .picture(node)
                .unwrap_or_else(|| run("<w:i/>", &format!("[{}]", word("alt")))),
            _ => self.inside(node),
        }
    }

    pub fn inside(&mut self, node: &Value) -> String {
        children(node)
            .iter()
            .map(|child| self.inline(child))
            .collect()
    }

    fn picture(&mut self, node: &Value) -> Option<String> {
        let attrs = &node["attrs"];
        let blob = attrs["src"].as_str()?.strip_prefix(UPLOAD)?;
        let end = match self
            .held
            .iter()
            .find(|one| one.blob == blob)?
            .media_type
            .as_str()
        {
            "image/png" => "png",
            "image/jpeg" => "jpeg",
            "image/gif" => "gif",
            _ => return None,
        };
        let file = acloud::blobs::get(blob).ok()?;
        let shown = pixels::of(&file)?;
        self.left = self.left.checked_sub(file.size)?;
        self.pictures += 1;
        let number = self.pictures;
        let name = format!("media/image{number}.{end}");
        self.pack.file(&format!("word/{name}"), &file).ok()?;
        let id = self.relate("image", &name, false);
        let wanted = attrs["width"]
            .as_u64()
            .and_then(|width| u32::try_from(width).ok());
        let wanted = wanted.unwrap_or(shown.0.saturating_mul(3) / 4).min(WIDEST);
        let (width, height) = pixels::fitted(shown, Some(wanted));
        let (width, height) = (width * POINT, height.min(WIDEST * 3) * POINT);
        let told = safe(attrs["alt"].as_str().unwrap_or_default());
        Some(format!(
            "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{width}\" cy=\"{height}\"/><wp:docPr id=\"{number}\" name=\"image{number}\" descr=\"{told}\"/>\
             <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{number}\" name=\"image{number}\"/><pic:cNvPicPr/></pic:nvPicPr>\
             <pic:blipFill><a:blip r:embed=\"r{id}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
             <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{width}\" cy=\"{height}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
        ))
    }
}
