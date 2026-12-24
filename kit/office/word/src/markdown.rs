use wordcraft_engine::doc::Document;
use wordcraft_engine::io::{ExportOptions, save_bytes_with};

const SOURCE: &str = "<img src=\"data:";
const NAMED: &str = "](image.";

pub(crate) fn with_pictures(document: &Document, written: Vec<u8>) -> Result<Vec<u8>, String> {
    let text = String::from_utf8(written).map_err(|error| error.to_string())?;
    if !text.contains(NAMED) {
        return Ok(text.into_bytes());
    }
    let page = save_bytes_with("page.html", document, None, &ExportOptions::default())?;
    let page = String::from_utf8_lossy(&page);
    Ok(filled(&text, &sources(&page)).unwrap_or(text).into_bytes())
}

fn sources(page: &str) -> Vec<&str> {
    page.split(SOURCE)
        .skip(1)
        .filter_map(|rest| rest.split_once('"').map(|(source, _)| source))
        .collect()
}

fn filled(text: &str, sources: &[&str]) -> Option<String> {
    let mut parts = text.split(NAMED);
    let mut out = parts.next()?.to_owned();
    let mut left = sources.iter();
    for part in parts {
        let (_, after) = part.split_once(')')?;
        out.push_str("](data:");
        out.push_str(left.next()?);
        out.push(')');
        out.push_str(after);
    }
    left.next().is_none().then_some(out)
}

#[cfg(test)]
mod tests {
    use super::{filled, sources};

    #[test]
    fn every_picture_gets_its_own_bytes_in_order() {
        let page = "<img src=\"data:image/png;base64,AA\" alt=\"a\"><p><img src=\"data:image/gif;base64,BB\">";
        assert_eq!(
            filled("![a](image.png) and ![](image.gif)", &sources(page)).as_deref(),
            Some("![a](data:image/png;base64,AA) and ![](data:image/gif;base64,BB)")
        );
    }

    #[test]
    fn words_that_only_look_like_a_picture_leave_the_text_alone() {
        assert_eq!(filled("`[x](image.png)`", &[]), None);
        assert_eq!(filled("no picture", &["image/png;base64,AA"]), None);
    }
}
