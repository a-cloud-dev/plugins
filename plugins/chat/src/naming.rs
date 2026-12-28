use acloud::prelude::*;

const LONGEST: usize = 200;
const NOBODYS: [&str; 5] = ["invalid", "test", "example", "localhost", "local"];

#[derive(Table)]
pub struct CloudName {
    pub id: Id,
    #[unique]
    pub only: bool,
    pub name: String,
    pub since: Timestamp,
}

pub struct Home {
    pub name: String,
}

impl Home {
    pub fn user(&self, person: &str) -> String {
        format!("@{person}:{}", self.name)
    }

    pub fn room(&self, room: &str) -> String {
        format!("!{room}:{}", self.name)
    }

    pub fn address(&self) -> String {
        format!("https://{}", self.name)
    }
}

fn is_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || one == b'-')
}

pub fn lasting(address: &str) -> Option<String> {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = match host.split_once(':') {
        Some((host, port)) if port.bytes().all(|one| one.is_ascii_digit()) => host,
        Some(_) => return None,
        None => host,
    };
    let name = host.trim_end_matches('.').to_ascii_lowercase();
    let labels: Vec<&str> = name.split('.').collect();
    let last = labels.last()?;
    let is_fit = labels.len() > 1
        && name.len() <= LONGEST
        && labels.iter().all(|label| is_label(label))
        && !last.bytes().all(|one| one.is_ascii_digit())
        && !NOBODYS.contains(last);
    is_fit.then_some(name)
}

pub fn known() -> Result<Option<Home>> {
    let found = CloudName::query().first()?;
    Ok(found.map(|one| Home { name: one.name }))
}

pub fn settled() -> Result<Option<Home>> {
    if let Some(home) = known()? {
        return Ok(Some(home));
    }
    let address = match acloud::cloud_address() {
        Ok(address) => address,
        Err(error) => {
            acloud::log::warn!("encrypted chats wait, the address is not known: {error}");
            return Ok(None);
        }
    };
    let Some(name) = lasting(&address) else {
        acloud::log::warn!("encrypted chats wait, keys cannot belong to {address}");
        return Ok(None);
    };
    acloud::db::statement(
        r#"INSERT INTO "cloud_name" ("only", "name", "since") VALUES (true, $1, $2)
            ON CONFLICT ("only") DO NOTHING"#,
    )
    .bind(name)
    .bind(Timestamp::now())
    .execute()?;
    known()
}

#[cfg(test)]
mod tests {
    use super::lasting;

    #[test]
    fn a_name_that_lasts_is_the_host_without_its_port() {
        for (address, name) in [
            ("https://cloud.example.org", "cloud.example.org"),
            ("https://Cloud.Example.org:8443", "cloud.example.org"),
            (
                "https://xn--bcher-kva.example.org/",
                "xn--bcher-kva.example.org",
            ),
        ] {
            assert_eq!(lasting(address).as_deref(), Some(name));
        }
    }

    #[test]
    fn a_name_that_cannot_last_is_refused() {
        for address in [
            "http://localhost:8080",
            "http://127.0.0.1:52195",
            "http://[::1]:8080",
            "https://192.168.1.4",
            "https://cloud",
            "https://cloud.example.test",
            "https://cloud.invalid",
            "https://cloud.example",
            "https://box.local",
            "https://a.localhost",
            "https://me@cloud.example.org",
            "https://-a.example.org",
            "",
        ] {
            assert_eq!(lasting(address), None, "{address}");
        }
    }
}
