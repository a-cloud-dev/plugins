use std::time::Duration;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::service::dns::{self, Mx};
use acloud::service::{Connection, SignIn, Trust, connect_secure, within};

use crate::connected::{Known, Outcome, PORT, REACH, Task, by_servers, outlet};
use crate::posting;
use crate::wire::packed::text_of;

const PATIENCE: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_secs(15);
const OFFER: &str = "CAPABILITY";
const MOST_LINES: usize = 100;
const LATER: [&str; 4] = ["[UNAVAILABLE]", "[INUSE]", "[SERVERBUG]", "[LIMIT]"];

fn unreached(error: &Error) -> Outcome {
    match error.kind() {
        ErrorKind::Limit => Outcome::Busy,
        _ => Outcome::Unreachable,
    }
}

async fn greeted(server: &str) -> Result<Option<(Connection, String)>> {
    let mut line = connect_secure(REACH, server, PORT, Trust::Verified).await?;
    let greeting = line.line().await?;
    let greeting = greeting.filter(|said| said.starts_with("* OK"));
    Ok(greeting.map(|said| (line, said.to_ascii_uppercase())))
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

fn is_busy(said: &str) -> bool {
    LATER.iter().any(|code| said.contains(code))
}

async fn offered(line: &mut Connection, greeting: String) -> Result<String> {
    if greeting.contains(OFFER) {
        return Ok(greeting);
    }
    line.send("a0 CAPABILITY\r\n").await?;
    let mut offered = String::new();
    for _ in 0..MOST_LINES {
        let said = line.line().await?.unwrap_or_default().to_ascii_uppercase();
        match said.strip_prefix("* ") {
            Some(said) if said.starts_with(OFFER) => said.clone_into(&mut offered),
            Some(said) if !said.starts_with("BYE") => {}
            _ if said.starts_with("A0 ") => return Ok(offered),
            _ => break,
        }
    }
    Err(Error::invalid("the server gave no answer"))
}

fn takes_only_login(offered: &str) -> bool {
    let mut words = offered.split([' ', ']', '[']);
    !words.clone().any(|word| word == "AUTH=PLAIN") && words.any(|word| word == "AUTH=LOGIN")
}

async fn signed_in(task: &Task) -> Result<Result<Connection, Outcome>> {
    let Some((mut line, greeting)) = greeted(&task.server).await? else {
        return Ok(Err(Outcome::Unreachable));
    };
    let is_login = takes_only_login(&offered(&mut line, greeting).await?);
    let (word, form) = match is_login {
        true => ("LOGIN", SignIn::Login),
        false => ("PLAIN", SignIn::Plain(&task.login)),
    };
    line.send(format!("a1 AUTHENTICATE {word}\r\n")).await?;
    let mut said = answer(&mut line).await?;
    if !said.starts_with('+') && !is_busy(&said.to_ascii_uppercase()) {
        return Ok(Err(Outcome::Unsuited));
    }
    if is_login && said.starts_with('+') {
        line.send(format!("{}\r\n", text_of(task.login.as_bytes())))
            .await?;
        said = answer(&mut line).await?;
    }
    if !said.starts_with('+') {
        return Ok(Err(Outcome::Unreachable));
    }
    line.send_secret(&task.key(), form).await?;
    let said = answer(&mut line).await?.to_ascii_uppercase();
    Ok(match said.strip_prefix("A1 ") {
        Some(said) if said.starts_with("OK") => Ok(line),
        Some(said) if said.starts_with("NO") && !is_busy(said) => Err(Outcome::Refused),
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

async fn way_out(domain: &str, server: &str) -> String {
    for name in [format!("smtp.{domain}"), server.to_owned()] {
        if posting::is_there(&name).await {
            return name;
        }
    }
    String::new()
}

pub async fn find(domain: &str) -> Outcome {
    if let Ok(Some(Mx::Servers(servers))) = dns::mx(domain).within(SHORT).await {
        match by_servers(servers.iter().map(|one| one.name.as_str())) {
            Some(Known::At(server)) => {
                return Outcome::Found {
                    server: server.to_owned(),
                    outlet: outlet(server).unwrap_or_default().to_owned(),
                };
            }
            Some(Known::Closed) => return Outcome::Closed,
            None => {}
        }
    }
    for name in ["imap", "mail"] {
        let server = format!("{name}.{domain}");
        if is_there(&server).await {
            let outlet = way_out(domain, &server).await;
            return Outcome::Found { server, outlet };
        }
    }
    Outcome::Unfound
}
