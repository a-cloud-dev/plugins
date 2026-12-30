use acloud::prelude::*;
use acloud::serde_json::{Map, Value, from_slice};
use acloud::serve::Served;

pub struct Asked {
    pairs: Vec<(String, String)>,
}

fn decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((first, after)) = rest.split_first() {
        let coded = after.get(..2).filter(|_| *first == b'%');
        let coded = coded.and_then(|two| std::str::from_utf8(two).ok());
        if let Some(byte) = coded.and_then(|two| u8::from_str_radix(two, 16).ok()) {
            bytes.push(byte);
            rest = &after[2..];
        } else {
            bytes.push(if *first == b'+' { b' ' } else { *first });
            rest = after;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

impl Asked {
    pub fn of(query: &str) -> Self {
        let pairs = query.split('&').filter(|pair| !pair.is_empty());
        let pairs = pairs.map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decoded(name), decoded(value))
        });
        Self {
            pairs: pairs.collect(),
        }
    }

    pub fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        let pairs = self.pairs.iter();
        pairs.map(|(name, value)| (name.as_str(), value.as_str()))
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let found = self.pairs().find(|(one, _)| *one == name);
        found.map(|(_, value)| value)
    }

    pub fn number(&self, name: &str) -> Option<i64> {
        self.get(name)?.trim().parse().ok()
    }

    pub fn with(&self, name: &str, value: i64) -> String {
        let others = self.pairs().filter(|(one, _)| *one != name);
        let mut query: String = others
            .map(|(name, value)| format!("{}={}&", encoded(name), encoded(value)))
            .collect();
        query.push_str(&format!("{name}={value}"));
        query
    }
}

pub fn encoded(text: &str) -> String {
    let one = |byte: u8| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            char::from(byte).to_string()
        } else {
            format!("%{byte:02X}")
        }
    };
    text.bytes().map(one).collect()
}

pub fn is_on(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

pub fn numbers(value: &str) -> Vec<i64> {
    let parts = value.split(',').map(str::trim);
    parts
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().unwrap_or(-1))
        .collect()
}

pub fn body(request: &Served) -> Result<Map<String, Value>> {
    match from_slice(&request.body) {
        Ok(Value::Object(body)) => Ok(body),
        _ => Err(Error::invalid("this is not a JSON object")),
    }
}

pub fn version(accept: Option<&str>) -> Option<i64> {
    let asked = accept.and_then(|accept| {
        let mut parts = accept.split([';', ',']).map(str::trim);
        parts.find_map(|part| part.strip_prefix("version="))
    });
    match asked.map(|asked| asked.trim_matches('"')) {
        None | Some("10") => Some(10),
        Some("9") => Some(9),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, numbers, version};

    #[test]
    fn a_query_is_read_and_written_again() {
        let asked = Asked::of("query=S%C3%BC%C3%9F+milch&page=1&x=100%&page_size=5");
        assert_eq!(asked.get("query"), Some("Süß milch"));
        assert_eq!(asked.get("x"), Some("100%"));
        assert_eq!(
            asked.with("page", 2),
            "query=S%C3%BC%C3%9F%20milch&x=100%25&page_size=5&page=2"
        );
        assert_eq!(numbers("3, 4,x"), [3, 4, -1]);
    }

    #[test]
    fn only_versions_that_are_kept_are_answered() {
        assert_eq!(version(None), Some(10));
        assert_eq!(version(Some("*/*")), Some(10));
        assert_eq!(version(Some("application/json; version=9")), Some(9));
        assert_eq!(version(Some("application/json;version=10")), Some(10));
        assert_eq!(version(Some("application/json; version=3")), None);
    }
}
