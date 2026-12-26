use acloud::fetch::{self, Reply};
use acloud::prelude::*;
use acloud::servers::Server;
use acloud::{secrets, serde_json, servers};

use super::{is_here, running};
use crate::context::Caller;
use crate::messenger as chat;
use crate::work::STAGE;

const SERVER: &str = "media";
const KEY: &str = "media_key";
const PASS_SECONDS: i64 = 60;
const COMMAND_SECONDS: i64 = 30;
const DEVICE: usize = 8;

#[derive(Settings)]
struct Options {
    media_key_name: Option<String>,
}

#[data]
pub struct Pass {
    pub address: String,
    pub place: String,
    pub identity: String,
    pub token: String,
}

#[data]
pub struct Order {
    pub call: Id,
    pub person: Option<String>,
}

#[data]
#[derive(Default)]
#[serde(default)]
struct Present {
    participants: Vec<Participant>,
}

#[data]
#[derive(Default)]
#[serde(default)]
struct Participant {
    identity: String,
    tracks: Vec<Track>,
}

#[data]
#[derive(Default)]
#[serde(default)]
struct Track {
    sid: String,
    source: String,
    muted: bool,
}

struct Stage {
    server: Server,
    key_name: String,
}

fn place_of(call: Id) -> String {
    format!("chat-call-{call}")
}

fn belongs(identity: &str, person: &str) -> bool {
    identity
        .rsplit_once(':')
        .is_some_and(|(id, _)| id == person)
}

impl Stage {
    fn load() -> Result<Option<Self>> {
        let Some(key_name) = Options::load()?.media_key_name else {
            return Ok(None);
        };
        let Some(server) = servers::list(SERVER)?.into_iter().next() else {
            return Ok(None);
        };
        if key_name.trim().is_empty() || !secrets::is_set(KEY)? {
            return Ok(None);
        }
        Ok(Some(Self {
            server,
            key_name: key_name.trim().to_owned(),
        }))
    }

    fn claims(&self, seconds: i64, video: serde_json::Value) -> serde_json::Value {
        let now = Timestamp::now().unix_seconds();
        serde_json::json!({"iss": self.key_name, "nbf": now, "exp": now + seconds, "video": video})
    }

    fn command(&self, name: &str, place: &str, body: &serde_json::Value) -> Result<Reply> {
        let grants = serde_json::json!({"room": place, "roomAdmin": true, "roomCreate": true});
        let url = self
            .server
            .url(&format!("/twirp/livekit.RoomService/{name}"));
        let reply = fetch::post(url)
            .bearer_signed(KEY, &self.claims(COMMAND_SECONDS, grants))
            .json(body)?
            .send()?;
        if reply.is_success() || reply.status == 404 {
            return Ok(reply);
        }
        Err(Error::new(acloud::ErrorKind::Unavailable, "problem.media"))
    }

    fn present(&self, place: &str) -> Result<Vec<Participant>> {
        let reply = self.command(
            "ListParticipants",
            place,
            &serde_json::json!({"room": place}),
        )?;
        if !reply.is_success() {
            return Ok(Vec::new());
        }
        Ok(reply.json::<Present>()?.participants)
    }
}

pub fn is_there() -> Result<bool> {
    Ok(Stage::load()?.is_some())
}

pub fn pass(caller: &Caller, room: &str) -> Result<Option<Pass>> {
    chat::open(caller, room)?;
    let Some(call) = running(room)? else {
        return Err(Error::not_found());
    };
    if !is_here(call.id, &caller.id)? {
        return Err(Error::denied());
    }
    let Some(stage) = Stage::load()? else {
        return Ok(None);
    };
    let place = place_of(call.id);
    let device: String = chat::new_id().chars().take(DEVICE).collect();
    let identity = format!("{}:{device}", caller.id);
    let grants = serde_json::json!({
        "room": place, "roomJoin": true, "canPublish": true, "canSubscribe": true,
        "canPublishData": true, "canUpdateOwnMetadata": true,
    });
    let mut claims = stage.claims(PASS_SECONDS, grants);
    claims["sub"] = identity.clone().into();
    claims["name"] = caller.name.clone().into();
    Ok(Some(Pass {
        address: stage.server.url("").replacen("https:", "wss:", 1),
        token: secrets::sign_jwt(KEY, &claims)?,
        place,
        identity,
    }))
}

pub fn hush(caller: &Caller, room: &str, person: Option<&str>) -> Result<()> {
    let Some(call) = super::led(caller, room)? else {
        return Ok(());
    };
    let Some(stage) = Stage::load()? else {
        return Ok(());
    };
    let place = place_of(call.id);
    for one in stage.present(&place)? {
        let is_meant = match person {
            Some(person) => belongs(&one.identity, person),
            None => !belongs(&one.identity, &caller.id),
        };
        if !is_meant {
            continue;
        }
        for track in one
            .tracks
            .iter()
            .filter(|one| one.source == "MICROPHONE" && !one.muted)
        {
            let wanted = serde_json::json!({
                "room": place, "identity": one.identity, "track_sid": track.sid, "muted": true,
            });
            stage.command("MutePublishedTrack", &place, &wanted)?;
        }
    }
    Ok(())
}

pub fn clear(call: Id) -> Result<()> {
    STAGE.enqueue(&Order { call, person: None })
}

pub fn remove(call: Id, person: &str) -> Result<()> {
    let order = Order {
        call,
        person: Some(person.to_owned()),
    };
    STAGE.enqueue(&order)?;
    let later = Timestamp::now().plus(std::time::Duration::from_secs(PASS_SECONDS.unsigned_abs()));
    STAGE.at(later).enqueue(&order)
}

pub fn carry_out(order: &Order) -> Result<()> {
    let Some(stage) = Stage::load()? else {
        return Ok(());
    };
    let place = place_of(order.call);
    let Some(person) = &order.person else {
        let whole = serde_json::json!({"room": place});
        return stage.command("DeleteRoom", &place, &whole).map(drop);
    };
    if is_here(order.call, person)? {
        return Ok(());
    }
    for one in stage.present(&place)? {
        if belongs(&one.identity, person) {
            let wanted = serde_json::json!({"room": place, "identity": one.identity});
            stage.command("RemoveParticipant", &place, &wanted)?;
        }
    }
    Ok(())
}
