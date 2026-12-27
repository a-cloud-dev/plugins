use acloud::blobs;
use acloud::prelude::*;
use mail_parser::DateTime;
use mailcraft_html::{escape, from_text, quotable, quote_to_text};

use crate::drawn;
use crate::store::Content;

const MOST: usize = 384 * 1024;
const LONGEST_HTML: usize = 300_000;
const GOES_ON: &str = "[…]";

pub struct Quote {
    pub text: String,
    pub html: String,
}

fn cut(text: &str, room: usize) -> &str {
    &text[..text.floor_char_boundary(room)]
}

fn heading(content: &Content) -> String {
    let envelope = content
        .shape
        .envelope
        .as_deref()
        .cloned()
        .unwrap_or_default();
    let author = envelope.from.first().map(|who| match who.name.as_str() {
        "" => format!("<{}>", who.address),
        name => format!("{name} <{}>", who.address),
    });
    let date = envelope.at.map(|at| {
        let date = DateTime::from_timestamp(at);
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} UTC",
            date.year, date.month, date.day, date.hour, date.minute
        )
    });
    let all: Vec<String> = [author, date].into_iter().flatten().collect();
    all.join(", ")
}

pub fn quote(content: &Content) -> Result<Quote> {
    let blob = blobs::get(&content.blob)?;
    let (text, html) = match drawn::html_of(&blob, &content.shape, LONGEST_HTML)? {
        Some((mut source, is_cut)) => {
            if is_cut {
                source.push_str(&from_text(GOES_ON));
            }
            let clean = quotable(&source);
            let text = quote_to_text(&clean);
            let html = match clean.len() <= MOST {
                true => clean,
                false => from_text(cut(&text, MOST / 2)),
            };
            (text, html)
        }
        None => {
            let (text, _) = drawn::text_of(&blob, &content.shape, MOST / 2)?;
            let html = from_text(&text);
            (text, html)
        }
    };
    let heading = heading(content);
    let lines: String = cut(&text, MOST)
        .lines()
        .map(|line| format!("> {line}\n"))
        .collect();
    Ok(Quote {
        text: format!("\n\n{heading}:\n{lines}"),
        html: format!(
            "<p>{}:</p><blockquote>{html}</blockquote>",
            escape(&heading)
        ),
    })
}
