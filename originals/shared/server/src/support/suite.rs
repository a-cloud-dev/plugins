use acloud_api::{HomeChat, HomeChatRoom, HomeMail, HomeMailRow, SuiteBadges};
use acloud_core::Cloud;
use acloud_core::mail::{Mailbox, Order, Query, Role};
use acloud_matrix::Matrix;

use crate::support::chat;
use crate::support::mail_views;

const LATEST_MAIL: i64 = 3;
const CHAT_ROOMS: usize = 4;

async fn inbox(cloud: &Cloud, user_id: i64) -> Option<Mailbox> {
    cloud
        .mail
        .mailboxes(user_id)
        .await
        .ok()?
        .into_iter()
        .find(|mailbox| mailbox.role() == Some(Role::Inbox))
}

async fn mail_unseen(cloud: &Cloud, user_id: i64) -> i64 {
    let Some(inbox) = inbox(cloud, user_id).await else {
        return 0;
    };
    cloud
        .mail
        .mailbox_status(user_id, inbox.id)
        .await
        .map_or(0, |status| status.unseen)
}

async fn chat_unread(cloud: &Cloud, user_id: i64) -> i64 {
    cloud.chat.unread_counts(user_id).await.map_or(0, |counts| {
        counts.iter().map(|count| count.notification_count).sum()
    })
}

pub async fn badges(cloud: &Cloud, user_id: i64) -> SuiteBadges {
    let (mail, chat) = tokio::join!(mail_unseen(cloud, user_id), chat_unread(cloud, user_id));
    SuiteBadges { mail, chat }
}

pub async fn home_mail(cloud: &Cloud, user_id: i64) -> Option<HomeMail> {
    let inbox = inbox(cloud, user_id).await?;
    let query = Query {
        order: Order::DateDescending,
        limit: Some(LATEST_MAIL),
        ..Query::default()
    };
    let (status, summaries) = tokio::join!(
        cloud.mail.mailbox_status(user_id, inbox.id),
        cloud.mail.thread_summaries(user_id, inbox.id, &query),
    );
    let status = status.ok()?;
    let latest = summaries
        .ok()?
        .iter()
        .map(|summary| {
            let row = mail_views::thread_row(summary);
            HomeMailRow {
                thread_id: row.thread_id,
                mailbox_id: row.message.mailbox_id,
                subject: row.subject,
                from: row.from,
                sent_at: row.sent_at,
                unseen: row.unseen,
            }
        })
        .collect();
    Some(HomeMail {
        unseen: status.unseen,
        latest,
    })
}

pub async fn home_chat(matrix: &Matrix, user_id: i64) -> Option<HomeChat> {
    let session = matrix.web_session(user_id, "web").await.ok()?;
    let (unread, previews) =
        chat::unread_preview(&matrix.cloud, user_id, &session.mxid, CHAT_ROOMS)
            .await
            .ok()?;
    let rooms = previews
        .into_iter()
        .map(|room| HomeChatRoom {
            id: room.id,
            name: room.name,
            unread: room.unread,
            preview: room.preview,
            latest_at: room.latest_at,
        })
        .collect();
    Some(HomeChat { unread, rooms })
}
