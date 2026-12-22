use acloud_api::{ChatHome, ChatNotificationView, ChatPerson, ChatRoomView};
use acloud_core::chat::StoredEvent;
use acloud_matrix::Matrix;

use super::detail::{self, Open};
use super::messages;
use super::names::Names;
use super::rooms::{self, Standing};

const NOTIFICATIONS: i64 = 20;
const PEOPLE: i64 = 200;

async fn notifications(
    matrix: &Matrix,
    user_id: i64,
    rooms: &Standing,
) -> acloud_core::Result<Vec<ChatNotificationView>> {
    let cloud = &matrix.cloud;
    let rows = cloud
        .chat
        .notifications(user_id, None, false, NOTIFICATIONS)
        .await?;
    let mut shown = Vec::new();
    for row in rows {
        let Ok(event) = cloud.chat.event(&row.room_id, user_id, &row.event_id).await else {
            continue;
        };
        shown.push((row, event));
    }
    let events: Vec<StoredEvent> = shown.iter().map(|(_, event)| event.clone()).collect();
    let names = Names::load(cloud, events.iter().map(|event| event.sender.as_str())).await?;
    Ok(shown
        .into_iter()
        .map(|(row, event)| ChatNotificationView {
            room_name: rooms.names.get(&row.room_id).cloned().unwrap_or_default(),
            sender_name: names.name(&event.sender),
            body: messages::preview(&event, &names)
                .split_once(": ")
                .map(|found| found.1.to_owned())
                .unwrap_or_default(),
            room_id: row.room_id,
            event_id: row.event_id,
            highlight: row.highlight,
            read: row.is_read,
            at: row.created_at.saturating_mul(1000),
        })
        .collect())
}

pub async fn home(open: &Open<'_>, room: Option<&str>) -> acloud_core::Result<ChatHome> {
    let cloud = &open.matrix.cloud;
    let detail_fut = async {
        match room {
            Some(id) => Ok(Some(detail::detail(open, id).await?)),
            None => Ok(None),
        }
    };
    let (standing, detail, raw_people, pushers) = tokio::try_join!(
        rooms::list(cloud, open.user_id, open.viewer),
        detail_fut,
        cloud.chat.search_people(open.user_id, "", PEOPLE),
        cloud.chat.pushers(open.user_id),
    )?;
    let people = raw_people
        .into_iter()
        .map(|(_, username, name)| ChatPerson { username, name })
        .collect();
    let notifications = notifications(open.matrix, open.user_id, &standing).await?;
    let list: Vec<ChatRoomView> = standing.list;
    Ok(ChatHome {
        rooms: list,
        room: detail,
        notifications,
        people,
        calls: open.calls,
        push_enabled: !pushers.is_empty(),
    })
}
