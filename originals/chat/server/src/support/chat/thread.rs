use std::collections::HashMap;

use acloud_api::ChatThread;
use acloud_core::Cloud;
use acloud_core::chat::{Direction, RelationQuery, StoredEvent};

use super::detail::Open;
use super::messages::{self, Context, Mode};
use super::names::Names;

const THREAD_WINDOW: i64 = 300;

pub(super) async fn extra_events(
    cloud: &Cloud,
    room: &str,
    user_id: i64,
    events: &[StoredEvent],
) -> HashMap<String, StoredEvent> {
    let mut found: HashMap<String, StoredEvent> = events
        .iter()
        .map(|event| (event.event_id.clone(), event.clone()))
        .collect();
    let wanted: Vec<String> = events
        .iter()
        .filter_map(|event| {
            event
                .content
                .get("m.relates_to")?
                .get("m.in_reply_to")?
                .get("event_id")?
                .as_str()
                .map(str::to_owned)
        })
        .filter(|id| !found.contains_key(id))
        .take(20)
        .collect();
    for id in wanted {
        if let Ok(event) = cloud.chat.event(room, user_id, &id).await {
            found.insert(id, event);
        }
    }
    found
}

pub(super) async fn thread_of(
    open: &Open<'_>,
    room: &str,
    root: &str,
    names: &Names,
) -> acloud_core::Result<Option<ChatThread>> {
    let cloud = &open.matrix.cloud;
    let Ok(root_event) = cloud.chat.event(room, open.user_id, root).await else {
        return Ok(None);
    };
    let replies = cloud
        .chat
        .relations(&RelationQuery {
            room_id: room.to_owned(),
            user_id: open.user_id,
            target: root.to_owned(),
            rel_type: Some("m.thread".to_owned()),
            event_type: None,
            backward: false,
            from: None,
            to: None,
            limit: 100,
            recurse: false,
        })
        .await?;
    let first = replies
        .events
        .first()
        .map_or(root_event.stream_pos, |event| event.stream_pos);
    let span = cloud
        .chat
        .timeline(
            room,
            open.user_id,
            Direction::Forward,
            Some(first.min(root_event.stream_pos) - 1),
            None,
            THREAD_WINDOW,
        )
        .await?
        .events;
    let mut all = vec![root_event];
    all.extend(replies.events);
    all.extend(span);
    all.sort_by_key(|event| event.stream_pos);
    all.dedup_by_key(|event| event.event_id.clone());
    let extra = extra_events(cloud, room, open.user_id, &all).await;
    let ctx = Context {
        viewer: open.viewer,
        names,
        extra: &extra,
        files_access: &open.files_access,
    };
    let mut built = messages::build(&all, &ctx, &Mode::Thread(root));
    let position = built.iter().position(|message| message.id == root);
    Ok(position.map(|at| {
        let head = built.remove(at);
        ChatThread {
            root: head,
            replies: built,
        }
    }))
}
