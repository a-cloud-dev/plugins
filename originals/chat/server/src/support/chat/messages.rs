use std::collections::{BTreeMap, HashMap};

use acloud_api::{ChatMedia, ChatMessage, ChatQuote, ChatReaction, ResourceAccess};
use acloud_core::chat::StoredEvent;
use serde_json::Value;

use super::names::Names;

const QUOTE_CHARS: usize = 140;

pub struct Context<'a> {
    pub viewer: &'a str,
    pub names: &'a Names,
    pub extra: &'a HashMap<String, StoredEvent>,
    pub files_access: &'a (ResourceAccess, bool),
}

pub enum Mode<'a> {
    Main,
    Thread(&'a str),
}

fn relation(event: &StoredEvent) -> (Option<&str>, Option<&str>) {
    let relates = event.content.get("m.relates_to");
    let kind = relates
        .and_then(|found| found.get("rel_type"))
        .and_then(Value::as_str);
    let target = relates
        .and_then(|found| found.get("event_id"))
        .and_then(Value::as_str);
    (kind, target)
}

fn reply_target(event: &StoredEvent) -> Option<&str> {
    event
        .content
        .get("m.relates_to")?
        .get("m.in_reply_to")?
        .get("event_id")?
        .as_str()
}

fn text_of(content: &Value) -> String {
    let body = content
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if content
        .get("m.relates_to")
        .and_then(|found| found.get("m.in_reply_to"))
        .is_some()
    {
        let stripped: Vec<&str> = body
            .lines()
            .skip_while(|line| line.starts_with("> "))
            .collect();
        return stripped.join("\n").trim_start().to_owned();
    }
    body.to_owned()
}

fn media_of(event: &StoredEvent) -> Option<ChatMedia> {
    let uri = event.content.get("url")?.as_str()?;
    let id = acloud_matrix::media_id_of(uri)?;
    let info = event.content.get("info");
    let mime = info
        .and_then(|found| found.get("mimetype"))
        .and_then(Value::as_str)
        .unwrap_or("application/octet-stream")
        .to_owned();
    Some(ChatMedia {
        id: id.to_owned(),
        name: text_of(&event.content),
        image: acloud_matrix::is_image(&mime),
        mime,
        size: info
            .and_then(|found| found.get("size"))
            .and_then(Value::as_i64)
            .unwrap_or(0),
    })
}

fn file_of(
    event: &StoredEvent,
    files_access: &(ResourceAccess, bool),
) -> Option<acloud_api::ChatFileRef> {
    let shared = event.content.get("org.acloud.file")?;
    let (access, mask_metadata) = files_access;
    let masked = *mask_metadata && !matches!(access, ResourceAccess::Available);
    let name = if masked {
        String::new()
    } else {
        shared.get("name")?.as_str()?.to_owned()
    };
    Some(acloud_api::ChatFileRef {
        id: shared.get("id")?.as_i64()?,
        name,
        role: shared.get("role")?.as_str()?.to_owned(),
        access: access.clone(),
        masked,
    })
}

fn kind_of(event: &StoredEvent) -> &'static str {
    match event.content.get("msgtype").and_then(Value::as_str) {
        Some("m.emote") => "emote",
        Some("m.notice") => "notice",
        Some("m.image") => "image",
        Some("m.file" | "m.audio" | "m.video") => "file",
        _ => "text",
    }
}

fn state_text(event: &StoredEvent, names: &Names) -> Option<String> {
    let content = &event.content;
    match event.event_type.as_str() {
        "m.room.member" => {
            let who = names.name(event.state_key.as_deref()?);
            match content.get("membership")?.as_str()? {
                "join" => Some("join".to_owned()),
                "leave" if event.state_key.as_deref() == Some(&event.sender) => {
                    Some("leave".to_owned())
                }
                "leave" | "ban" => Some(format!("removed|{who}")),
                "invite" => Some(format!("invite|{who}")),
                _ => None,
            }
        }
        "m.room.name" => Some(format!("name|{}", content.get("name")?.as_str()?)),
        "m.room.topic" => Some(format!("topic|{}", content.get("topic")?.as_str()?)),
        _ => None,
    }
}

fn quote(event: &StoredEvent, ctx: &Context<'_>, found: &Aggregates) -> ChatQuote {
    let current = found
        .edits
        .get(&event.event_id)
        .cloned()
        .unwrap_or_else(|| text_of(&event.content));
    let body: String = current.chars().take(QUOTE_CHARS).collect();
    ChatQuote {
        id: event.event_id.clone(),
        sender_name: ctx.names.name(&event.sender),
        body,
    }
}

fn mentions_me(event: &StoredEvent, viewer: &str) -> bool {
    let mentions = event.content.get("m.mentions");
    let listed = mentions
        .and_then(|found| found.get("user_ids"))
        .and_then(Value::as_array)
        .is_some_and(|users| users.iter().any(|user| user.as_str() == Some(viewer)));
    listed
        || mentions
            .and_then(|found| found.get("room"))
            .and_then(Value::as_bool)
            == Some(true)
}

struct Aggregates {
    edits: HashMap<String, String>,
    reactions: HashMap<String, BTreeMap<String, Vec<String>>>,
    threads: HashMap<String, i64>,
}

fn aggregate(events: &[StoredEvent]) -> Aggregates {
    let senders: HashMap<&str, &str> = events
        .iter()
        .map(|event| (event.event_id.as_str(), event.sender.as_str()))
        .collect();
    let mut found = Aggregates {
        edits: HashMap::new(),
        reactions: HashMap::new(),
        threads: HashMap::new(),
    };
    for event in events.iter().filter(|event| event.redacted_by.is_none()) {
        let (kind, target) = relation(event);
        let (Some(kind), Some(target)) = (kind, target) else {
            continue;
        };
        match (event.event_type.as_str(), kind) {
            ("m.room.message", "m.replace")
                if senders.get(target) == Some(&event.sender.as_str()) =>
            {
                if let Some(body) = event.content.get("m.new_content").map(text_of) {
                    found.edits.insert(target.to_owned(), body);
                }
            }
            ("m.reaction", "m.annotation") => {
                let key = event.content["m.relates_to"]["key"]
                    .as_str()
                    .unwrap_or_default();
                found
                    .reactions
                    .entry(target.to_owned())
                    .or_default()
                    .entry(key.chars().take(32).collect())
                    .or_default()
                    .push(event.sender.clone());
            }
            (_, "m.thread") => *found.threads.entry(target.to_owned()).or_default() += 1,
            _ => {}
        }
    }
    found
}

fn reactions_of(senders: &BTreeMap<String, Vec<String>>, ctx: &Context<'_>) -> Vec<ChatReaction> {
    senders
        .iter()
        .map(|(key, who)| ChatReaction {
            key: key.clone(),
            count: i64::try_from(who.len()).unwrap_or(i64::MAX),
            mine: who.iter().any(|sender| sender == ctx.viewer),
            names: who
                .iter()
                .take(10)
                .map(|sender| ctx.names.name(sender))
                .collect(),
        })
        .collect()
}

fn message(
    event: &StoredEvent,
    ctx: &Context<'_>,
    found: &Aggregates,
    state: Option<String>,
) -> ChatMessage {
    let encrypted = event.event_type == "m.room.encrypted";
    let redacted = event.redacted_by.is_some();
    let body = match (&state, encrypted, redacted) {
        (Some(text), _, _) => text.clone(),
        (_, true, _) | (_, _, true) => String::new(),
        _ => found
            .edits
            .get(&event.event_id)
            .cloned()
            .unwrap_or_else(|| text_of(&event.content)),
    };
    let (kind, target) = relation(event);
    let known = |id: &str| ctx.extra.get(id);
    ChatMessage {
        id: event.event_id.clone(),
        sender: event.sender.clone(),
        sender_name: ctx.names.name(&event.sender),
        sender_username: Names::username(&event.sender),
        at: event.origin_server_ts,
        kind: if state.is_some() {
            "state"
        } else {
            kind_of(event)
        }
        .to_owned(),
        own: event.sender == ctx.viewer,
        edited: found.edits.contains_key(&event.event_id) && !redacted,
        mentions_me: !redacted && mentions_me(event, ctx.viewer),
        reply_to: reply_target(event).map(|id| {
            known(id).map_or_else(
                || ChatQuote {
                    id: id.to_owned(),
                    sender_name: String::new(),
                    body: String::new(),
                },
                |target| quote(target, ctx, found),
            )
        }),
        thread_root: (kind == Some("m.thread")).then(|| target.unwrap_or_default().to_owned()),
        thread_replies: found.threads.get(&event.event_id).copied().unwrap_or(0),
        reactions: found
            .reactions
            .get(&event.event_id)
            .map(|who| reactions_of(who, ctx))
            .unwrap_or_default(),
        file: if redacted {
            None
        } else {
            file_of(event, ctx.files_access)
        },
        media: if redacted || encrypted {
            None
        } else {
            media_of(event)
        },
        body,
        redacted,
        encrypted,
    }
}

pub fn build(events: &[StoredEvent], ctx: &Context<'_>, mode: &Mode<'_>) -> Vec<ChatMessage> {
    let found = aggregate(events);
    events
        .iter()
        .filter_map(|event| {
            let (kind, _) = relation(event);
            if kind == Some("m.replace") || kind == Some("m.annotation") {
                return None;
            }
            let state = match event.event_type.as_str() {
                "m.room.message" | "m.room.encrypted" => None,
                _ => Some(state_text(event, ctx.names)?),
            };
            let built = message(event, ctx, &found, state);
            let keep = match mode {
                Mode::Main => built.thread_root.is_none(),
                Mode::Thread(root) => {
                    built.id == *root || built.thread_root.as_deref() == Some(root)
                }
            };
            keep.then_some(built)
        })
        .collect()
}

pub fn preview(event: &StoredEvent, names: &Names) -> String {
    if event.event_type == "m.room.encrypted" {
        return String::new();
    }
    let text = text_of(&event.content);
    let text = if text.is_empty() {
        "…".to_owned()
    } else {
        text
    };
    let line: String = text
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect();
    format!("{}: {line}", names.name(&event.sender))
}
