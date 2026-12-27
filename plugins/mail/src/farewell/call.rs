use std::future::Future;
use std::time::Duration;

use acloud::prelude::*;
use acloud::service::{Trust, connect_secure};

use super::Reply;
use crate::wire::{Next, Port, Stream, Way};

const PORT: u16 = 443;
const PATIENCE: Duration = Duration::from_secs(20);
const LONGEST_LINE: usize = 1000;
const WORDS: &str = "List-Unsubscribe=One-Click";

pub trait Doors {
    type Way: Way;
    fn open(&self, host: &str) -> impl Future<Output = Result<Self::Way>>;
}

pub struct Internet;

impl Doors for Internet {
    type Way = Port;

    async fn open(&self, host: &str) -> Result<Port> {
        let found = connect_secure("farewell", host, PORT, Trust::Verified);
        Ok(Port::new(found.within(PATIENCE).await?, true))
    }
}

pub fn parts(link: &str) -> Option<(String, String)> {
    let rest = link.strip_prefix("https://")?;
    let rest = rest.split('#').next()?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    let host = host.strip_suffix(":443").unwrap_or(host);
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    let is_plain = path.chars().all(|c| c.is_ascii_graphic());
    if !host.contains('.') || !host.chars().all(is_name) || !is_plain {
        return None;
    }
    let slash = if path.starts_with('/') { "" } else { "/" };
    Some((host.to_ascii_lowercase(), format!("{slash}{path}")))
}

fn meaning(line: &[u8]) -> Reply {
    let line = String::from_utf8_lossy(line);
    let mut words = line.split_ascii_whitespace();
    let is_http = words.next().is_some_and(|word| word.starts_with("HTTP/"));
    match words.next().and_then(|code| code.parse::<u16>().ok()) {
        Some(200..=299) if is_http => Reply::Yes,
        Some(408 | 429 | 500..=599) if is_http => Reply::Later,
        _ => Reply::No,
    }
}

async fn ask(doors: &impl Doors, host: &str, path: &str) -> Result<Reply> {
    let mut stream = Stream::new(doors.open(host).await?);
    stream.say(format!(
        "POST {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: Mail\r\nAccept: */*\r\n\
         Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{WORDS}",
        WORDS.len()
    ));
    Ok(match stream.line(LONGEST_LINE, PATIENCE).await? {
        Next::Found(line) => meaning(&line),
        Next::TooLong => Reply::No,
        Next::Late | Next::Gone => Reply::Later,
    })
}

pub async fn call(doors: &impl Doors, link: &str) -> Reply {
    let Some((host, path)) = parts(link) else {
        return Reply::No;
    };
    match ask(doors, &host, &path).await {
        Ok(reply) => reply,
        Err(error) => {
            acloud::log::info!("a sender could not be asked: {error}");
            Reply::Later
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Reply, meaning, parts};

    #[test]
    fn a_link_names_a_server_and_a_path() {
        let read = |link: &str| parts(link).map(|(host, path)| format!("{host} {path}"));
        for (link, wanted) in [
            (
                "https://News.example.com/out?id=7#top",
                "news.example.com /out?id=7",
            ),
            ("https://example.com:443?id=7", "example.com /?id=7"),
            ("https://example.com", "example.com /"),
        ] {
            assert_eq!(read(link).as_deref(), Some(wanted), "{link}");
        }
        for link in [
            "http://example.com/",
            "https://example.com:8443/",
            "https://ada@example.com/",
            "https://localhost/",
            "https://example.com/a\r\nHost: b",
            "https://b\u{fc}cher.example/",
        ] {
            assert_eq!(read(link), None, "{link}");
        }
    }

    #[test]
    fn only_a_clear_yes_counts() {
        for (line, wanted) in [
            ("HTTP/1.1 200 OK\r\n", Reply::Yes),
            ("HTTP/1.1 204\r\n", Reply::Yes),
            ("HTTP/1.1 302 Found\r\n", Reply::No),
            ("HTTP/1.1 404 Not Found\r\n", Reply::No),
            ("HTTP/1.1 503 Busy\r\n", Reply::Later),
            ("SSH-2.0 200\r\n", Reply::No),
        ] {
            assert_eq!(meaning(line.as_bytes()), wanted, "{line}");
        }
    }
}
