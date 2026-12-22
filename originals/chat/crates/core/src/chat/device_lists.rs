use super::Chat;
use crate::Result;

impl Chat {
    pub async fn max_device_list_pos(&self) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE((SELECT pos FROM chat_streams WHERE name = 'device_lists'), 0)",
        )
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn device_list_changes(&self, since: i64, until: Option<i64>) -> Result<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT DISTINCT user_id FROM chat_device_list_changes \
             WHERE stream_pos > $1 AND stream_pos <= $2 ORDER BY user_id",
        )
        .bind(since)
        .bind(until.unwrap_or(i64::MAX))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn device_list_changes_for(
        &self,
        viewer_id: i64,
        since: i64,
        until: Option<i64>,
    ) -> Result<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT DISTINCT c.user_id FROM chat_device_list_changes c \
             WHERE c.stream_pos > $2 AND c.stream_pos <= $3 AND (c.user_id = $1 OR EXISTS ( \
               SELECT 1 FROM chat_memberships a JOIN chat_memberships b ON b.room_id = a.room_id \
               WHERE a.user_id = $1 AND a.membership = 'join' \
               AND b.user_id = c.user_id AND b.membership = 'join')) \
             ORDER BY c.user_id",
        )
        .bind(viewer_id)
        .bind(since)
        .bind(until.unwrap_or(i64::MAX))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn prune_device_list_changes(&self, keep_after: i64) -> Result<u64> {
        let removed = sqlx::query("DELETE FROM chat_device_list_changes WHERE stream_pos <= $1")
            .bind(keep_after)
            .execute(&self.db)
            .await?;
        Ok(removed.rows_affected())
    }
}
