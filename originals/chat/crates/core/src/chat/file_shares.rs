use super::Chat;
use crate::Result;

impl Chat {
    pub async fn record_file_share(
        &self,
        room_id: &str,
        grantee_id: i64,
        sharer_id: i64,
        share_id: i64,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO chat_file_shares (share_id, room_id, grantee_id, sharer_id) \
             VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
        )
        .bind(share_id)
        .bind(room_id)
        .bind(grantee_id)
        .bind(sharer_id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn room_file_shares(
        &self,
        room_id: &str,
        grantee_id: i64,
    ) -> Result<Vec<(i64, i64)>> {
        Ok(sqlx::query_as(
            "SELECT sharer_id, share_id FROM chat_file_shares WHERE room_id = $1 AND grantee_id = $2",
        )
        .bind(room_id)
        .bind(grantee_id)
        .fetch_all(&self.db)
        .await?)
    }
}
