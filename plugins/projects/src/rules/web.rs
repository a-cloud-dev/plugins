use acloud::http::Method;
use acloud::prelude::*;
use acloud::serde_json::{self, Value, json};
use acloud::{fetch, jobs, servers};

use super::{Action, act};
use crate::issue::{Loaded, unchecked};
use crate::tables::{NewRuleLog, Rule, RuleLog};
use crate::work::jobs as own;
use crate::{dates, fail};

const SERVERS: &str = "requests";
const MOST_TRIES: u32 = 4;
const LONGEST_PATH: usize = 500;
const LONGEST_BODY: usize = 2000;

#[acloud::data]
#[derive(Clone)]
pub struct Call {
    pub to: String,
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: String,
}

#[acloud::data]
pub struct Sending {
    pub rule: i64,
    pub issue: i64,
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

fn named(server: &servers::Server) -> String {
    match server.port {
        443 => server.host.clone(),
        port => format!("{}:{port}", server.host),
    }
}

pub fn known() -> Result<Vec<String>> {
    Ok(servers::list(SERVERS)?.iter().map(named).collect())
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
    let path = path.to_owned();
    serde_json::to_string(&Call { path, ..call }).map_err(acloud::Error::internal)
}

fn in_address(value: &str) -> String {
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

fn told(loaded: &Loaded, rule: &str) -> Result<String> {
    let values = act::values(loaded)?;
    let value = |word: &str| {
        let found = values.iter().find(|(name, _)| *name == word);
        found.map(|(_, value)| value.clone()).unwrap_or_default()
    };
    let issue = json!({
        "key": value("{key}"), "summary": value("{summary}"), "status": value("{status}"),
        "assignee": value("{assignee}"), "reporter": value("{reporter}"), "due": value("{due}"),
    });
    Ok(json!({"rule": rule, "project": loaded.project.key, "issue": issue}).to_string())
}

pub fn queue(rule: &Rule, loaded: &Loaded, action: &Action) -> Result<()> {
    let call: Call = serde_json::from_str(&action.argument).map_err(acloud::Error::internal)?;
    let body = if call.body.trim().is_empty() {
        told(loaded, &rule.name)?
    } else {
        act::filled(loaded, &call.body, in_json)?
    };
    own::SEND_WEB.enqueue(&Sending {
        rule: rule.id.get(),
        issue: loaded.issue.id.get(),
        call: Call {
            path: act::filled(loaded, &call.path, in_address)?,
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
    let request = fetch::request(method, server.url(&call.path));
    let request = if has_body {
        let request = request.header("content-type", "application/json");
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
    if let (Some(rule), Ok(issue)) = (rule, unchecked(sending.issue)) {
        RuleLog::insert(NewRuleLog {
            project_id: rule.project_id,
            rule_id: rule.id.get(),
            issue_id: issue.issue.id.get(),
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
