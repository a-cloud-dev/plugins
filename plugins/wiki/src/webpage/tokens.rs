use quick_xml::escape::resolve_html5_entity;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub closed: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Open(Tag),
    Close(String),
    Text(String),
    Raw(&'a str),
}

const VOID: [&str; 9] = [
    "area", "base", "br", "col", "hr", "img", "input", "link", "meta",
];

impl Tag {
    pub fn get(&self, name: &str) -> &str {
        let found = self.attrs.iter().find(|(held, _)| held == name);
        found.map_or("", |(_, value)| value)
    }

    pub fn has(&self, class: &str) -> bool {
        self.get("class").split_whitespace().any(|one| one == class)
    }
}

pub struct Tokens<'a> {
    rest: &'a str,
}

pub fn tokens(text: &str) -> Tokens<'_> {
    Tokens { rest: text }
}

pub fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let end = rest.find(';').filter(|end| *end <= 32);
        match end.and_then(|end| Some((entity(&rest[..end])?, end))) {
            Some((found, end)) => {
                out.push_str(&found);
                rest = &rest[end + 1..];
            }
            None => out.push('&'),
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<String> {
    let Some(number) = name.strip_prefix('#') else {
        return resolve_html5_entity(name).map(str::to_owned);
    };
    let code = match number.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => number.parse().ok()?,
    };
    char::from_u32(code)
        .filter(|c| *c != '\0')
        .map(String::from)
}

fn end_of_tag(text: &str) -> Option<usize> {
    let mut quote = None;
    for (at, byte) in text.bytes().enumerate() {
        match (quote, byte) {
            (Some(open), found) if open == found => quote = None,
            (None, b'"' | b'\'') => quote = Some(byte),
            (None, b'>') => return Some(at),
            _ => {}
        }
    }
    None
}

fn attributes(mut text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    loop {
        text = text.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        if text.is_empty() {
            return found;
        }
        let end = text
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(text.len());
        let name = text[..end].to_lowercase();
        text = text[end..].trim_start();
        let Some(after) = text.strip_prefix('=') else {
            found.push((name, String::new()));
            continue;
        };
        let after = after.trim_start();
        let (value, rest) = match after.chars().next().filter(|c| matches!(c, '"' | '\'')) {
            Some(quote) => after[1..].split_once(quote).unwrap_or((&after[1..], "")),
            None => after.split_once(char::is_whitespace).unwrap_or((after, "")),
        };
        found.push((name, decode(value)));
        text = rest;
    }
}

fn tag(text: &str) -> Tag {
    let end = text
        .find(|c: char| c.is_whitespace() || c == '/')
        .unwrap_or(text.len());
    let name = text[..end].to_lowercase();
    Tag {
        closed: text.ends_with('/') || VOID.contains(&name.as_str()),
        attrs: attributes(&text[end..]),
        name,
    }
}

impl<'a> Tokens<'a> {
    fn cut(&mut self, end: Option<usize>, after: usize) -> &'a str {
        let end = end.unwrap_or(self.rest.len());
        let part = &self.rest[..end];
        self.rest = self.rest.get(end + after..).unwrap_or("");
        part
    }

    fn drop_raw(&mut self, name: &str) {
        let close = format!("</{name}");
        let at = self
            .rest
            .find(&close)
            .or_else(|| self.rest.find(&close.to_uppercase()));
        self.cut(at, 0);
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        loop {
            if self.rest.is_empty() {
                return None;
            }
            let starts_tag = |text: &str| {
                let next = text[1..].chars().next();
                next.is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
            };
            if !self.rest.starts_with('<') || !starts_tag(self.rest) {
                let first = self.rest.chars().next().map_or(0, char::len_utf8);
                let at = self.rest[first..].find('<').map(|at| at + first);
                return Some(Token::Text(decode(self.cut(at, 0))));
            }
            if let Some(after) = self.rest.strip_prefix("<!--") {
                self.rest = after;
                self.cut(after.find("-->"), 3);
                continue;
            }
            if let Some(after) = self.rest.strip_prefix("<![CDATA[") {
                self.rest = after;
                return Some(Token::Raw(self.cut(after.find("]]>"), 3)));
            }
            self.rest = &self.rest[1..];
            let inner = self.cut(end_of_tag(self.rest), 1);
            if inner.starts_with(['!', '?']) {
                continue;
            }
            if let Some(name) = inner.strip_prefix('/') {
                return Some(Token::Close(name.trim().to_lowercase()));
            }
            let found = tag(inner);
            if matches!(found.name.as_str(), "script" | "style" | "noscript") && !found.closed {
                self.drop_raw(&found.name);
            }
            return Some(Token::Open(found));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn careless_markup_is_still_read() {
        let text = "a < b &amp; &uuml;&#x21;&nope; <P class='x y' hidden data-n=3>t<br/><!-- <b> --><script>if (a<b) {}</script><![CDATA[<raw>]]></P";
        let found: Vec<Token> = tokens(text).collect();
        assert_eq!(found[0], Token::Text("a ".to_owned()));
        assert_eq!(found[1], Token::Text("< b & ü!&nope; ".to_owned()));
        let Token::Open(p) = &found[2] else {
            panic!("a tag")
        };
        assert!(p.has("y") && p.get("data-n") == "3" && !p.closed);
        assert!(matches!(&found[4], Token::Open(tag) if tag.closed));
        assert_eq!(found[7], Token::Raw("<raw>"));
        assert_eq!(found.last(), Some(&Token::Close("p".to_owned())));
    }
}
