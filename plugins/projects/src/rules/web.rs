use acloud::http::Method;
use acloud::prelude::*;
use acloud::serde_json::{self, Map, Value, json};
use acloud::{fetch, jobs, servers};

use super::{Action, Ground, Turn};
use crate::issue::unchecked;
use crate::tables::{NewRuleLog, Rule, RuleLog};
use crate::work::jobs as own;
use crate::{dates, fail};

const SERVERS: &str = "requests";
const MOST_TRIES: u32 = 4;
const LONGEST_PATH: usize = 500;
const LONGEST_BODY: usize = 2000;
const MOST_HEADERS: usize = 10;
const TOLD: [&str; 6] = ["key", "summary", "status", "assignee", "reporter", "due"];
const FIXED_HEADERS: [&str; 5] = [
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "te",
];

#[acloud::data]
#[derive(Clone)]
pub struct Call {
    pub to: String,
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub headers: String,
}

#[acloud::data]
pub struct Sending {
    pub rule: i64,
    pub issue: Option<i64>,
    pub call: Call,
}

fn method(name: &str) -> Option<Method> {
    Some(match name {
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "PATCH" => Method::Patch,
        "GET" => Method::Get,
        "DELETE" => Method::Delete,
        _ => return None,
    })
}

pub fn named(server: &servers::Server) -> String {
    match server.port {
        443 => server.host.clone(),
        port => format!("{}:{port}", server.host),
    }
}

pub fn known() -> Result<Vec<String>> {
    Ok(servers::list(SERVERS)?.iter().map(named).collect())
}

fn pairs(headers: &str) -> Vec<(&str, &str)> {
    let lines = headers.lines().filter(|line| !line.trim().is_empty());
    lines
        .map(|line| line.split_once(':').unwrap_or((line, "")))
        .map(|(name, value)| (name.trim(), value.trim()))
        .collect()
}

fn sound_headers(headers: &str) -> Result<()> {
    let pairs = pairs(headers);
    let is_name = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
    let sound = |(name, value): &(&str, &str)| {
        !name.is_empty()
            && !value.is_empty()
            && name.chars().all(is_name)
            && !FIXED_HEADERS.contains(&name.to_lowercase().as_str())
            && value.chars().all(|c| c == ' ' || c.is_ascii_graphic())
    };
    if pairs.len() <= MOST_HEADERS
        && headers.chars().count() <= LONGEST_BODY
        && pairs.iter().all(sound)
    {
        return Ok(());
    }
    Err(fail::invalid(
        "Write each header on a line of its own, as “Name: value”, ten at most.",
        "Bitte jede Kopfzeile in eine eigene Zeile schreiben, als „Name: Wert“, höchstens zehn.",
    ))
}

pub fn checked(argument: &str) -> Result<String> {
    let wrong = || {
        fail::invalid(
            "Choose a server and a path that begins with /.",
            "Bitte einen Server wählen und einen Pfad, der mit / beginnt.",
        )
    };
    let call: Call = serde_json::from_str(argument).map_err(|_| wrong())?;
    let path = call.path.trim();
    let is_sound = path.starts_with('/')
        && path.chars().count() <= LONGEST_PATH
        && !path.chars().any(|c| c.is_whitespace() || c.is_control());
    if !is_sound || method(&call.method).is_none() || !known()?.contains(&call.to) {
        return Err(wrong());
    }
    if call.body.chars().count() > LONGEST_BODY {
        return Err(fail::invalid(
            "The content has up to 2000 characters.",
            "Der Inhalt hat höchstens 2000 Zeichen.",
        ));
    }
    sound_headers(&call.headers)?;
    let path = path.to_owned();
    serde_json::to_string(&Call { path, ..call }).map_err(acloud::Error::internal)
}

pub fn in_address(value: &str) -> String {
    let mut found = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            found.push(char::from(byte));
        } else {
            found.push_str(&format!("%{byte:02X}"));
        }
    }
    found
}

fn in_json(value: &str) -> String {
    let quoted = Value::from(value).to_string();
    quoted[1..quoted.len() - 1].to_owned()
}

fn told(turn: &Turn<'_>, on: Ground) -> Result<String> {
    let project = &on.project.key;
    if on.issue.is_none() {
        return Ok(json!({"rule": turn.name, "project": project, "about": turn.told}).to_string());
    }
    let mut issue = Map::new();
    for word in TOLD {
        let value = turn.value(on, word)?.unwrap_or_default();
        issue.insert(word.to_owned(), Value::from(value));
    }
    Ok(json!({"rule": turn.name, "project": project, "issue": issue}).to_string())
}

pub fn queue<'g>(turn: &Turn<'_>, on: impl Into<Ground<'g>>, action: &Action) -> Result<()> {
    let on = on.into();
    let call: Call = serde_json::from_str(&action.argument).map_err(acloud::Error::internal)?;
    let body = if call.body.trim().is_empty() {
        told(turn, on)?
    } else {
        turn.filled(on, &call.body, in_json)?
    };
    own::SEND_WEB.enqueue(&Sending {
        rule: turn.rule,
        issue: on.issue.map(|issue| issue.id.get()),
        call: Call {
            path: turn.filled(on, &call.path, in_address)?,
            body,
            ..call
        },
    })
}

fn answered(call: &Call) -> Result<u16> {
    let server = servers::list(SERVERS)?
        .into_iter()
        .find(|server| named(server) == call.to)
        .ok_or_else(fail::not_found)?;
    let method = method(&call.method).unwrap_or(Method::Post);
    let has_body = !matches!(method, Method::Get | Method::Delete);
    let given = pairs(&call.headers);
    let is_typed = given
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
    let request = fetch::request(method, server.url(&call.path));
    let request = given.iter().fold(request, |request, (name, value)| {
        request.header(name, *value)
    });
    let request = if has_body {
        let request = match is_typed {
            true => request,
            false => request.header("content-type", "application/json"),
        };
        request.body(call.body.clone().into_bytes())
    } else {
        request
    };
    Ok(request.send()?.status)
}

pub fn send(sending: &Sending) -> Result<()> {
    let answer = answered(&sending.call);
    let outcome = match &answer {
        Ok(200..=399) => return Ok(()),
        Ok(status) => status.to_string(),
        Err(error) => error.message().to_owned(),
    };
    let is_final = matches!(answer, Ok(400..=499));
    if !is_final && jobs::attempt() < MOST_TRIES {
        return Err(acloud::Error::internal(outcome));
    }
    let rule = Rule::find(Id::from(sending.rule))?;
    let issue = sending.issue.map(unchecked).transpose();
    if let (Some(rule), Ok(issue)) = (rule, issue) {
        RuleLog::insert(NewRuleLog {
            project_id: rule.project_id,
            rule_id: rule.id.get(),
            issue_id: issue.map(|issue| issue.issue.id.get()),
            gone: String::new(),
            at: dates::now(),
            outcome: "failed".to_owned(),
            detail: format!("{}: {outcome}", sending.call.to),
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_keep_the_shape_of_what_they_are_put_into() {
        assert_eq!(in_address("a b/ü"), "a%20b%2F%C3%BC");
        assert_eq!(in_json("say \"hi\"\n"), "say \\\"hi\\\"\\n");
    }
}
