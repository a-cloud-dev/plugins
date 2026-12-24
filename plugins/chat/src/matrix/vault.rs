use acloud::serde_json::{Value, json};

use super::house::{Deposit, House, Vault};
use super::wire::{Answered, Ask, Refusal, Reply, text};

const MOST: usize = 2000;

fn shown(vault: &Vault) -> Value {
    json!({
        "algorithm": vault.algorithm,
        "auth_data": vault.auth,
        "count": vault.count,
        "etag": vault.etag.to_string(),
        "version": vault.version.to_string(),
    })
}

fn unknown() -> Refusal {
    Refusal::missing("Unknown backup version")
}

fn latest(house: &dyn House) -> Answered<Vault> {
    house
        .vault(None)?
        .ok_or_else(|| Refusal::missing("No current backup version"))
}

fn number(version: &str) -> Answered<i64> {
    version.parse().map_err(|_| unknown())
}

fn versions(house: &dyn House, parts: &[&str], ask: &Ask) -> Answered<Value> {
    let auth = |body: &Value| {
        let auth = body.get("auth_data").cloned();
        auth.ok_or_else(|| Refusal::absent("auth_data"))
    };
    match (ask.method.as_str(), parts) {
        ("GET", []) => Ok(shown(&latest(house)?)),
        ("POST", []) => {
            let body = ask.json()?;
            let algorithm = text(&body, "/algorithm");
            let algorithm = algorithm.ok_or_else(|| Refusal::absent("algorithm"))?;
            let version = house.open_vault(algorithm, &auth(&body)?)?;
            Ok(json!({ "version": version.to_string() }))
        }
        (method, [version]) => {
            let found = house.vault(Some(number(version)?))?.ok_or_else(unknown)?;
            match method {
                "GET" => return Ok(shown(&found)),
                "PUT" => house.change_vault(found.version, &auth(&ask.json()?)?)?,
                "DELETE" => house.drop_vault(found.version)?,
                _ => return Err(Refusal::unrecognized()),
            }
            Ok(json!({}))
        }
        _ => Err(Refusal::unrecognized()),
    }
}

fn deposit(room: &str, session: &str, value: &Value) -> Answered<Deposit> {
    if value.get("session_data").is_none() {
        return Err(Refusal::absent("session_data"));
    }
    let count = |name: &str| value[name].as_i64().unwrap_or_default();
    Ok(Deposit {
        room: room.to_owned(),
        session: session.to_owned(),
        first: count("first_message_index"),
        forwarded: count("forwarded_count"),
        verified: value["is_verified"] == true,
        data: value["session_data"].clone(),
    })
}

fn of_room(room: &str, body: &Value) -> Answered<Vec<Deposit>> {
    let sessions = body["sessions"].as_object().into_iter().flatten();
    sessions
        .map(|(session, value)| deposit(room, session, value))
        .collect()
}

fn brought(parts: &[&str], body: &Value) -> Answered<Vec<Deposit>> {
    let found = match parts {
        [] => {
            let mut all = Vec::new();
            for (room, sessions) in body["rooms"].as_object().into_iter().flatten() {
                all.extend(of_room(room, sessions)?);
            }
            all
        }
        [room] => of_room(room, body)?,
        [room, session, ..] => vec![deposit(room, session, body)?],
    };
    if found.len() > MOST {
        return Err(Refusal::new(413, "M_TOO_LARGE", "Too many keys at once"));
    }
    Ok(found)
}

fn session(found: &Deposit) -> Value {
    json!({
        "first_message_index": found.first,
        "forwarded_count": found.forwarded,
        "is_verified": found.verified,
        "session_data": found.data,
    })
}

fn told(parts: &[&str], found: &[Deposit]) -> Answered<Value> {
    match parts {
        [] => {
            let mut rooms = json!({});
            for one in found {
                rooms[&one.room]["sessions"][&one.session] = session(one);
            }
            Ok(json!({ "rooms": rooms }))
        }
        [_] => {
            let mut sessions = json!({});
            for one in found {
                sessions[&one.session] = session(one);
            }
            Ok(json!({ "sessions": sessions }))
        }
        _ => found
            .first()
            .map(session)
            .ok_or_else(|| Refusal::missing("Unknown key")),
    }
}

fn wrong(vault: &Vault) -> Reply {
    Reply::with(
        403,
        &json!({
            "errcode": "M_WRONG_ROOM_KEYS_VERSION",
            "error": "This is not the current backup",
            "current_version": vault.version.to_string(),
        }),
    )
}

fn keys(house: &dyn House, parts: &[&str], ask: &Ask) -> Answered {
    if parts.len() > 2 {
        return Err(Refusal::unrecognized());
    }
    let asked = ask.asked();
    let version = asked.get("version");
    let version = number(version.ok_or_else(|| Refusal::absent("version"))?)?;
    let current = latest(house)?;
    if current.version != version {
        return Ok(wrong(&current));
    }
    let place = (parts.first().copied(), parts.get(1).copied());
    match ask.method.as_str() {
        "GET" => return Ok(told(parts, &house.deposits(version, place)?)?.into()),
        "PUT" => house.deposit(version, &brought(parts, &ask.json()?)?)?,
        "DELETE" => house.withdraw(version, place)?,
        _ => return Err(Refusal::unrecognized()),
    }
    let now = latest(house)?;
    Ok(json!({ "etag": now.etag.to_string(), "count": now.count }).into())
}

pub fn answer(house: &dyn House, parts: &[&str], ask: &Ask) -> Answered {
    match parts {
        ["version", rest @ ..] => versions(house, rest, ask).map(Reply::from),
        ["keys", rest @ ..] => keys(house, rest, ask),
        _ => Err(Refusal::unrecognized()),
    }
}
