use std::fmt::Write;

fn is_invalid(character: char) -> bool {
    (character < ' ' && !matches!(character, '\t' | '\n' | '\r'))
        || matches!(character, '\u{fffe}' | '\u{ffff}')
}

fn needs_escape(byte: u8) -> bool {
    matches!(byte, b'&' | b'<' | b'>' | b'"')
        || (byte < b' ' && !matches!(byte, b'\t' | b'\n' | b'\r'))
}

pub fn escape_into(out: &mut String, text: &str) {
    if !text.bytes().any(needs_escape) && !text.contains(['\u{fffe}', '\u{ffff}']) {
        out.push_str(text);
        return;
    }
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other if is_invalid(other) => out.push('\u{fffd}'),
            other => out.push(other),
        }
    }
}

pub fn open(out: &mut String, tag: &str) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
}

pub fn close(out: &mut String, tag: &str) {
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

pub fn text_element(out: &mut String, tag: &str, text: &str) {
    open(out, tag);
    escape_into(out, text);
    close(out, tag);
}

pub fn int_element(out: &mut String, tag: &str, value: i64) {
    open(out, tag);
    write!(out, "{value}").ok();
    close(out, tag);
}

pub fn raw_element(out: &mut String, tag: &str, markup: &str) {
    open(out, tag);
    out.push_str(markup);
    close(out, tag);
}
