use std::borrow::Cow;

const SPACE: &str = "spreadsheetDrawing";
const OURS: &str = "xdr:";

pub(super) fn ours(text: &str) -> Cow<'_, str> {
    let own = text.split("xmlns").skip(1).find_map(|rest| {
        let (name, rest) = rest.split_once('=')?;
        let address = rest.trim_start().split(['"', '\'']).nth(1)?;
        address.ends_with(SPACE).then(|| name.trim())
    });
    match own.map(|name| name.trim_start_matches(':')) {
        None | Some("xdr") => text.into(),
        Some("") => prefixed(text).into(),
        Some(name) => text
            .replace(&format!("<{name}:"), &format!("<{OURS}"))
            .replace(&format!("</{name}:"), &format!("</{OURS}"))
            .into(),
    }
}

fn prefixed(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for (at, part) in text.split('<').enumerate() {
        if at > 0 {
            out.push('<');
        }
        let (close, rest) = part
            .strip_prefix('/')
            .map_or(("", part), |rest| ("/", rest));
        let end = rest.find(|sign: char| !sign.is_alphanumeric());
        let is_bare =
            at > 0 && end != Some(0) && !rest[end.unwrap_or(rest.len())..].starts_with(':');
        out.push_str(close);
        if is_bare {
            out.push_str(OURS);
        }
        out.push_str(rest);
    }
    out
}
