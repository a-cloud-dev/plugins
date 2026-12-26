use gridcraft_engine::model::Sheet;
use serde_json::{Value as Json, json};

fn held(sheet: &Sheet) -> [(&'static str, &str, bool); 6] {
    let print = &sheet.print;
    let (first, even) = (print.different_first, print.different_odd_even);
    [
        ("header", &print.header, true),
        ("footer", &print.footer, true),
        ("firstHeader", &print.first_header, first),
        ("firstFooter", &print.first_footer, first),
        ("evenHeader", &print.even_header, even),
        ("evenFooter", &print.even_footer, even),
    ]
}

pub(crate) fn margins(sheet: &Sheet) -> impl Iterator<Item = Json> + '_ {
    let used = held(sheet)
        .into_iter()
        .filter(|(_, text, on)| *on && !text.is_empty());
    used.map(|(edge, text, _)| {
        json!({ "cell": "", "text": text, "times": 1, "lang": null, "edge": edge })
    })
}

pub(crate) fn mended(sheet: &Sheet, edge: &str, text: &str, to: &str) -> Option<Json> {
    let (name, _, _) = held(sheet)
        .into_iter()
        .find(|(name, held, _)| *name == edge && *held == text)?;
    Some(json!({ name: to }))
}

fn code(rest: &str) -> usize {
    let mut signs = rest.chars();
    match signs.next() {
        Some('"') => rest
            .get(1..)
            .and_then(|name| name.find('"'))
            .map_or(1, |at| at + 2),
        Some('K') => {
            let digits = signs
                .take(6)
                .take_while(|sign| sign.is_ascii_hexdigit() || matches!(sign, '+' | '-'));
            1 + digits.count()
        }
        Some(sign) if sign.is_ascii_digit() => {
            rest.chars().take_while(char::is_ascii_digit).count()
        }
        Some(sign) => sign.len_utf8(),
        None => 0,
    }
}

pub(crate) fn bare(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        let long = code(after);
        out.push_str(before);
        out.push_str(&" ".repeat(1 + long));
        rest = after.get(long..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}
