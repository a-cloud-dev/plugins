use std::time::Duration;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::db;
use acloud::fetch::{self, Content, Reply, Request};
use acloud::http::Method;
use acloud::prelude::*;
use acloud::secrets;
use acloud::serde_json::Value;
use acloud::servers::{self, Server};
use sha2::{Digest, Sha256};

use super::packing::{Fields, Packed, packed};
use crate::language::refuse;

const PATIENCE: Duration = Duration::from_secs(30);
const MOST_GROUPS: usize = 20;
const KEY_LETTERS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Github,
    Gitlab,
    Gitea,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Gitlab => "gitlab",
            Self::Gitea => "gitea",
        }
    }

    pub fn of(name: &str) -> Self {
        match name {
            "github" => Self::Github,
            "gitlab" => Self::Gitlab,
            _ => Self::Gitea,
        }
    }
}

enum Place {
    Known(&'static str),
    Entered(Server),
}

pub struct Host {
    pub kind: Kind,
    pub page: String,
    pub api: String,
    place: Place,
    key: String,
}

fn hidden(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn escaped(text: &str) -> String {
    let mut found = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            found.push(char::from(byte));
        } else {
            found.push_str(&format!("%{byte:02X}"));
        }
    }
    found
}

pub fn branch_path(branch: &str) -> String {
    branch.split('/').map(escaped).collect::<Vec<_>>().join("/")
}

pub fn branch_name(branch: &str) -> String {
    escaped(branch)
}

fn is_part(part: &str) -> bool {
    let is_plain = |one: char| one.is_ascii_alphanumeric() || "-_.".contains(one);
    !part.is_empty() && !part.chars().all(|one| one == '.') && part.chars().all(is_plain)
}

fn split(address: &str) -> Option<(String, String)> {
    let address = address.trim().trim_end_matches('/');
    let ssh = address
        .strip_prefix("git@")
        .and_then(|rest| rest.split_once(':'));
    let (server, path) = match ssh {
        Some(parts) => parts,
        None => address
            .strip_prefix("https://")
            .unwrap_or(address)
            .split_once('/')?,
    };
    let path = path.split("/-/").next().unwrap_or(path);
    let mut parts: Vec<&str> = path.split('/').collect();
    if server == "github.com" {
        parts.truncate(2);
    }
    let path = parts.join("/");
    let path = path.strip_suffix(".git").unwrap_or(&path);
    let count = path.split('/').count();
    let is_good = (2..=MOST_GROUPS).contains(&count) && path.split('/').all(is_part);
    is_good.then(|| (server.to_lowercase(), path.to_owned()))
}

fn named(server: &Server) -> String {
    match server.port {
        443 => server.host.clone(),
        port => format!("{}:{port}", server.host),
    }
}

fn place_of(server: &str) -> Result<Place> {
    match server {
        "github.com" => return Ok(Place::Known("api.github.com")),
        "gitlab.com" => return Ok(Place::Known("gitlab.com")),
        _ => {}
    }
    let entered = servers::list("code")?;
    let found = entered.into_iter().find(|one| named(one) == server);
    found.map(Place::Entered).ok_or_else(|| {
        refuse(
            "This server is not known here. An administrator can enter it in the settings of this app",
            "Dieser Server ist hier nicht bekannt. Die Verwaltung kann ihn in den Einstellungen dieser App eintragen",
        )
    })
}

impl Host {
    pub fn at(address: &str, kind: Option<Kind>) -> Result<Self> {
        let (server, path) = split(address).ok_or_else(|| {
            refuse(
                "Enter the address of the repository, such as https://github.com/harbour/thesis",
                "Gib die Adresse des Repositorys ein, etwa https://github.com/hafen/arbeit",
            )
        })?;
        let place = place_of(&server)?;
        let kind = match (&place, kind) {
            (_, Some(kind)) => kind,
            (Place::Known("api.github.com"), None) => Kind::Github,
            (Place::Known(_), None) => Kind::Gitlab,
            (Place::Entered(server), None) => kind_of(server),
        };
        let api = match kind {
            Kind::Github => format!("https://api.github.com/repos/{path}"),
            Kind::Gitlab => format!("https://{server}/api/v4/projects/{}", escaped(&path)),
            Kind::Gitea => format!("https://{server}/api/v1/repos/{path}"),
        };
        let whose = hidden(&format!("{}\n{server}", me()?.id));
        Ok(Self {
            kind,
            page: format!("https://{server}/{path}"),
            api,
            place,
            key: format!("code:{}", &whose[..KEY_LETTERS]),
        })
    }

    pub fn server(&self) -> &str {
        let rest = self.page.strip_prefix("https://").unwrap_or(&self.page);
        rest.split('/').next().unwrap_or_default()
    }

    pub fn has_key(&self) -> Result<bool> {
        secrets::is_set(&self.key)
    }

    pub fn set_key(&self, key: &str) -> Result<()> {
        match &self.place {
            Place::Known(server) => secrets::set_mine(&self.key, key.trim(), *server),
            Place::Entered(server) => secrets::set_mine(&self.key, key.trim(), server),
        }
        .map_err(|error| match error.kind() {
            ErrorKind::Invalid => refuse(
                "This is not a key: it is one line without spaces",
                "Das ist kein Schlüssel: Er ist eine Zeile ohne Leerzeichen",
            ),
            _ => error,
        })
    }

    pub fn drop_key(&self) -> Result<()> {
        match self.has_key()? {
            true => secrets::remove(&self.key),
            false => Ok(()),
        }
    }

    pub fn trying<T>(&mut self, key: &str, ask: impl FnOnce(&Self) -> Result<T>) -> Result<T> {
        let trial = format!("{}:new", self.key);
        let kept = std::mem::replace(&mut self.key, trial);
        let asked = self
            .set_key(key)
            .and_then(|()| db::save())
            .and_then(|()| ask(self));
        let dropped = self.drop_key();
        self.key = kept;
        dropped?;
        if asked.is_ok() {
            self.set_key(key)?;
        }
        db::save()?;
        asked
    }

    fn unsent(&self, error: &Error) -> Error {
        let server = self.server();
        match error.kind() {
            ErrorKind::Limit => refuse(
                &format!("{server} was asked too often, or its answer is too large"),
                &format!("{server} wurde zu oft gefragt, oder die Antwort ist zu groß"),
            ),
            _ => refuse(
                &format!("{server} does not answer. Try again later"),
                &format!("{server} antwortet nicht. Versuch es später noch einmal"),
            ),
        }
    }

    fn ready(&self, request: Request) -> Result<Request> {
        let request = request
            .header("user-agent", "acloud-latex")
            .timeout(PATIENCE);
        Ok(match (self.has_key()?, self.kind) {
            (false, _) => request,
            (true, Kind::Gitlab) => request.secret_header("private-token", &self.key),
            (true, _) => request.bearer(&self.key),
        })
    }

    fn sent(&self, request: Request) -> Result<Reply> {
        let sent = self.ready(request)?.send();
        sent.map_err(|error| self.unsent(&error))
    }

    pub fn found(&self, path: &str) -> Result<Option<Value>> {
        let request =
            fetch::get(format!("{}{path}", self.api)).header("accept", "application/json");
        let reply = self.sent(request)?;
        if [404, 409].contains(&reply.status) {
            return Ok(None);
        }
        self.read(&reply).map(Some)
    }

    pub fn told(&self, method: Method, path: &str, fields: &Fields) -> Result<Value> {
        let request = fetch::request(method, format!("{}{path}", self.api))
            .header("accept", "application/json")
            .header("content-type", "application/json");
        let reply = match packed(fields)? {
            Packed::Small(bytes) => self.sent(request.body(bytes))?,
            Packed::Large(blob) => {
                let reply = self.sent(request.blob(&blob));
                blob.release()?;
                reply?
            }
        };
        self.read(&reply)
    }

    pub fn blob(&self, path: &str, accept: &str) -> Result<Option<Blob>> {
        let request = fetch::get(format!("{}{path}", self.api)).header("accept", accept);
        let reply = match self.ready(request)?.send() {
            Err(error) if is_too_large(&error) => return Ok(None),
            Ok(reply) if reply.status == 413 => return Ok(None),
            other => other.map_err(|error| self.unsent(&error))?,
        };
        self.accepted(&reply)?;
        match reply.content {
            Content::Blob(blob) => Ok(Some(blob)),
            _ => blobs::store("file", "application/octet-stream", &reply.bytes()?).map(Some),
        }
    }

    fn read(&self, reply: &Reply) -> Result<Value> {
        self.accepted(reply)?;
        Ok(reply.json().unwrap_or(Value::Null))
    }

    fn accepted(&self, reply: &Reply) -> Result<()> {
        let server = self.server();
        Err(match reply.status {
            200..=299 => return Ok(()),
            401 | 403 if !self.has_key()? => refuse(
                &format!("{server} asks for a key. Enter yours"),
                &format!("{server} verlangt einen Schlüssel. Gib deinen ein"),
            ),
            401 => refuse(
                &format!("{server} does not accept your key. Enter a new one"),
                &format!("{server} nimmt deinen Schlüssel nicht an. Gib einen neuen ein"),
            ),
            403 => refuse(
                &format!("{server} does not allow this with your key"),
                &format!("{server} erlaubt das mit deinem Schlüssel nicht"),
            ),
            404 => absent(),
            400 | 409 | 422 => refuse(
                &format!(
                    "{server} did not take the files. Fetch the changes first. If that does not help, the branch is protected there"
                ),
                &format!(
                    "{server} hat die Dateien nicht angenommen. Hol zuerst die Änderungen. Hilft das nicht, ist der Branch dort geschützt"
                ),
            ),
            429 => refuse(
                &format!("{server} was asked too often. Try again in a while"),
                &format!("{server} wurde zu oft gefragt. Versuch es in einer Weile noch einmal"),
            ),
            status => refuse(
                &format!("{server} answered with {status}. Try again later"),
                &format!("{server} hat mit {status} geantwortet. Versuch es später noch einmal"),
            ),
        })
    }
}

fn is_too_large(error: &Error) -> bool {
    error.kind() == ErrorKind::Limit && error.message().contains("too large")
}

pub fn absent() -> Error {
    refuse(
        "This repository was not found, or your key does not reach it",
        "Dieses Repository wurde nicht gefunden, oder dein Schlüssel reicht nicht so weit",
    )
}

fn kind_of(server: &Server) -> Kind {
    let asked = fetch::get(server.url("/api/v1/version")).header("accept", "application/json");
    let version = asked.send().ok().filter(Reply::is_success);
    let version = version.and_then(|reply| reply.json::<Value>().ok());
    match version.is_some_and(|found| found["version"].is_string()) {
        true => Kind::Gitea,
        false => Kind::Gitlab,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_as_people_copy_it() {
        let github = Some(("github.com".to_owned(), "harbour/thesis".to_owned()));
        for address in [
            "https://github.com/harbour/thesis",
            " https://GitHub.com/harbour/thesis/ ",
            "https://github.com/harbour/thesis.git",
            "https://github.com/harbour/thesis/tree/main/text",
            "git@github.com:harbour/thesis.git",
            "github.com/harbour/thesis",
        ] {
            assert_eq!(split(address), github, "{address}");
        }
        assert_eq!(
            split("https://git.example:3000/a/b/c/-/tree/main"),
            Some(("git.example:3000".to_owned(), "a/b/c".to_owned()))
        );
    }

    #[test]
    fn an_answer_that_is_too_large_is_no_server_asked_too_often() {
        let limit = |message: &str| Error::new(ErrorKind::Limit, message);
        assert!(is_too_large(&limit("the answer is too large")));
        assert!(!is_too_large(&limit("too many requests in a minute")));
    }

    #[test]
    fn an_address_cannot_lead_elsewhere() {
        for address in [
            "",
            "https://github.com/harbour",
            "https://gitlab.com/harbour/../user",
            "https://gitlab.com/harbour/a?x=1",
            "https://gitlab.com/harbour/a#b",
            "https://gitlab.com/harbour//a",
            "https://gitlab.com/harbour/a b",
            "https://gitlab.com/%2e%2e/a",
        ] {
            assert_eq!(split(address), None, "{address}");
        }
        assert_eq!(branch_path("a/b c?#"), "a/b%20c%3F%23");
    }
}
