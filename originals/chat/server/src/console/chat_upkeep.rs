use acloud_core::Cloud;
use acloud_core::secret::unix_now;
use acloud_matrix::Matrix;
use laravel::prelude::Inject;

const NOTIFICATION_DAYS: i64 = 30;
const DEVICE_LIST_KEEP: i64 = 100_000;
const SECONDS_PER_DAY: i64 = 86_400;

pub async fn chat_upkeep(cloud: Inject<Cloud>, matrix: Inject<Matrix>) -> laravel::Result<()> {
    let left = matrix
        .leave_ended_accounts()
        .await
        .map_err(|error| laravel::Error::msg(format!("{error:?}")))?;
    let notifications = cloud
        .chat
        .prune_notifications(unix_now() - NOTIFICATION_DAYS * SECONDS_PER_DAY)
        .await?;
    let queued = cloud
        .chat
        .prune_push_queue(unix_now() - SECONDS_PER_DAY)
        .await?;
    let newest = cloud.chat.max_device_list_pos().await?;
    let changes = cloud
        .chat
        .prune_device_list_changes(newest - DEVICE_LIST_KEEP)
        .await?;
    tracing::info!(left, notifications, queued, changes, "chat upkeep done");
    Ok(())
}
