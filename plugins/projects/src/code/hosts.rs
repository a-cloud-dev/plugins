use acloud::fetch::{self, Reply, Request};
use acloud::http::Method;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::read::text;
use crate::fail;
use crate::rules::web::in_address;

const GITHUB: &str = "https://github.com/";
const GITLAB: &str = "https://gitlab.com/";

pub struct Host<'a> {
    pub key: &'static str,
    page: &'a str,
}

fn is_path(path: &str, parts: std::ops::RangeInclusive<usize>) -> bool {
    let is_part = |part: &str| {
        !part.is_empty()
            && !part.chars().all(|c| c == '.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    parts.contains(&path.split('/').count()) && path.split('/').all(is_part)
}

const MOST_GROUPS: usize = 22;

impl<'a> Host<'a> {
    pub fn of(kind: &str, page: &'a str) -> Self {
        let key = match kind {
            "gitlab" => "gitlab",
            _ if page.starts_with(GITHUB) => "github",
            _ => "gitea",
        };
        Self {
            key,
            page: page.trim_end_matches('/'),
        }
    }

    fn address(&self) -> Option<String> {
        if self.key == "github" {
            let path = self.page.strip_prefix(GITHUB)?;
            is_path(path, 2..=2).then_some(())?;
            return Some(format!("https://api.github.com/repos/{path}"));
        }
        let (server, path) = self.page.strip_prefix("https://")?.split_once('/')?;
        is_path(path, 2..=MOST_GROUPS).then_some(())?;
        if self.key == "gitlab" {
            let path = in_address(path);
            return Some(format!("https://{server}/api/v4/projects/{path}"));
        }
        let mut parts = self.page.rsplitn(3, '/');
        let (name, owner, server) = (parts.next()?, parts.next()?, parts.next()?);
        Some(format!("{server}/api/v1/repos/{owner}/{name}"))
    }

    pub fn server(&self) -> &str {
        let at = self.page.strip_prefix("https://").unwrap_or_default();
        match self.key {
            "github" => "api.github.com",
            _ => at.split('/').next().unwrap_or_default(),
        }
    }

    pub fn is_named(&self) -> bool {
        self.key == "github" || self.page.starts_with(GITLAB)
    }

    pub fn branch_page(&self, name: &str) -> String {
        let place = match self.key {
            "github" => "tree",
            "gitlab" => "-/tree",
            _ => "src/branch",
        };
        format!("{}/{place}/{name}", self.page)
    }

    fn asked(&self, request: Request) -> Result<Value> {
        let request = request
            .header("accept", "application/json")
            .header("user-agent", "acloud-projects");
        let request = match self.key {
            "gitlab" => request.secret_header("private-token", self.key),
            _ => request.bearer(self.key),
        };
        let reply = request.send().map_err(|error| self.silent(&error))?;
        self.refused(&reply)?;
        Ok(reply.json().unwrap_or(Value::Null))
    }

    fn silent(&self, error: &acloud::Error) -> acloud::Error {
        let (server, why) = (self.server(), error.message());
        fail::invalid(
            &format!("{server} was not reached: {why}"),
            &format!("{server} war nicht zu erreichen: {why}"),
        )
    }

    fn refused(&self, reply: &Reply) -> Result<()> {
        let server = self.server();
        Err(match reply.status {
            200..=299 => return Ok(()),
            401 | 403 => fail::invalid(
                &format!(
                    "{server} refuses the key. An administrator of a.cloud can enter a new one in the settings of this app."
                ),
                &format!(
                    "{server} lehnt den Schlüssel ab. Die Administration von a.cloud kann in den Einstellungen dieser App einen neuen eintragen."
                ),
            ),
            404 => fail::invalid(
                "The repository or the branch to start from was not found, or the key does not reach it.",
                "Das Repository oder der Ausgangs-Branch wurde nicht gefunden, oder der Schlüssel reicht nicht so weit.",
            ),
            400 | 409 | 422 => fail::invalid(
                "This branch exists already, or the branch to start from does not.",
                "Diesen Branch gibt es schon, oder es gibt den Ausgangs-Branch nicht.",
            ),
            status => fail::invalid(
                &format!("{server} answered with {status}. Try again later."),
                &format!("{server} hat mit {status} geantwortet. Bitte später erneut versuchen."),
            ),
        })
    }

    fn start(&self, address: &str, from: &str) -> Result<String> {
        if !from.is_empty() {
            return Ok(from.to_owned());
        }
        let repository = self.asked(fetch::get(address))?;
        Ok(text(&repository, "/default_branch").to_owned())
    }

    fn on_github(&self, address: &str, name: &str, from: &str) -> Result<()> {
        let from = self.start(address, from)?;
        let found = self.asked(fetch::get(format!("{address}/git/ref/heads/{from}")))?;
        let body = json!({"ref": format!("refs/heads/{name}"), "sha": text(&found, "/object/sha")});
        self.asked(fetch::post(format!("{address}/git/refs")).json(&body)?)
            .map(drop)
    }

    fn on_gitlab(&self, address: &str, name: &str, from: &str) -> Result<()> {
        let from = in_address(&self.start(address, from)?);
        let asked = format!(
            "{address}/repository/branches?branch={}&ref={from}",
            in_address(name)
        );
        self.asked(fetch::request(Method::Post, asked)).map(drop)
    }

    fn on_gitea(&self, address: &str, name: &str, from: &str) -> Result<()> {
        let mut body = json!({"new_branch_name": name});
        if !from.is_empty() {
            body["old_ref_name"] = json!(format!("refs/heads/{from}"));
        }
        self.asked(fetch::post(format!("{address}/branches")).json(&body)?)
            .map(drop)
    }

    pub fn create(&self, name: &str, from: &str) -> Result<()> {
        let address = self.address().ok_or_else(fail::not_found)?;
        match self.key {
            "github" => self.on_github(&address, name, from),
            "gitlab" => self.on_gitlab(&address, name, from),
            _ => self.on_gitea(&address, name, from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_to_ask_follows_from_the_page_of_the_repository() {
        for (kind, page, address) in [
            (
                "git",
                "https://github.com/harbour/web",
                "https://api.github.com/repos/harbour/web",
            ),
            (
                "git",
                "https://git.example:3000/code/harbour/web/",
                "https://git.example:3000/code/api/v1/repos/harbour/web",
            ),
            (
                "gitlab",
                "https://git.example/harbour/ships/web",
                "https://git.example/api/v4/projects/harbour%2Fships%2Fweb",
            ),
        ] {
            assert_eq!(Host::of(kind, page).address().as_deref(), Some(address));
        }
        for page in [
            "",
            "https://github.com/harbour/web/../../user",
            "https://github.com/harbour/web?x=",
            "https://git.example/harbour/../web",
        ] {
            assert_eq!(Host::of("git", page).address(), None, "{page}");
        }
    }
}
