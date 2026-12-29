use std::time::Duration;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::service::dns::{self, Mx};
use acloud::service::{Connection, SignIn, Trust, connect_secure, within};

use crate::connected::{Known, Outcome, PORT, REACH, Task, by_servers};

const PATIENCE: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_secs(15);
const MOST_LINES: usize = 100;
const LATER: [&str; 4] = ["[UNAVAILABLE]", "[INUSE]", "[SERVERBUG]", "[LIMIT]"];

fn unreached(error: &Error) -> Outcome {
    match error.kind() {
        ErrorKind::Limit => Outcome::Busy,
        _ => Outcome::Unreachable,
    }
}

async fn greeted(server: &str) -> Result<Option<Connection>> {
    let mut line = connect_secure(REACH, server, PORT, Trust::Verified).await?;
    let greeting = line.line().await?;
    let is_ready = greeting.is_some_and(|said| said.starts_with("* OK"));
    Ok(is_ready.then_some(line))
}

async fn answer(line: &mut Connection) -> Result<String> {
    for _ in 0..MOST_LINES {
        match line.line().await? {
            Some(said) if said.starts_with("* BYE") => break,
            Some(said) if said.starts_with('*') => {}
            Some(said) => return Ok(said),
            None => break,
        }
    }
    Err(Error::invalid("the server gave no answer"))
}

async fn signed_in(task: &Task) -> Result<Result<Connection, Outcome>> {
    let Some(mut line) = greeted(&task.server).await? else {
        return Ok(Err(Outcome::Unreachable));
    };
    line.send("a1 AUTHENTICATE PLAIN\r\n").await?;
    if !answer(&mut line).await?.starts_with('+') {
        return Ok(Err(Outcome::Unreachable));
    }
    line.send_secret(&task.key(), SignIn::Plain(&task.login))
        .await?;
    let said = answer(&mut line).await?.to_ascii_uppercase();
    Ok(match said.strip_prefix("A1 ") {
        Some(said) if said.starts_with("OK") => Ok(line),
        Some(said) if said.starts_with("NO") && !LATER.iter().any(|code| said.contains(code)) => {
            Err(Outcome::Refused)
        }
        _ => Err(Outcome::Unreachable),
    })
}

pub async fn enter(task: &Task) -> Result<Connection, Outcome> {
    let entered = within(PATIENCE, signed_in(task)).await;
    entered.unwrap_or_else(|error| Err(unreached(&error)))
}

async fn is_there(server: &str) -> bool {
    matches!(within(SHORT, greeted(server)).await, Ok(Some(_)))
}

pub async fn find(domain: &str) -> Outcome {
    if let Ok(Some(Mx::Servers(servers))) = dns::mx(domain).within(SHORT).await {
        match by_servers(servers.iter().map(|one| one.name.as_str())) {
            Some(Known::At(server)) => return Outcome::Found(server.to_owned()),
            Some(Known::Closed) => return Outcome::Closed,
            None => {}
        }
    }
    for name in ["imap", "mail"] {
        let server = format!("{name}.{domain}");
        if is_there(&server).await {
            return Outcome::Found(server);
        }
    }
    Outcome::Unfound
}
