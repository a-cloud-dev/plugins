use super::Chat;
use super::event::Membership;
use super::read::RoomListItem;
use crate::Result;

impl Chat {
    pub async fn live_rooms_of(&self, user_id: i64) -> Result<Vec<RoomListItem>> {
        let mut rooms = self
            .rooms_of_user(user_id, Some(Membership::Join), 1000, 0)
            .await?;
        rooms.extend(
            self.rooms_of_user(user_id, Some(Membership::Invite), 1000, 0)
                .await?,
        );
        Ok(rooms)
    }

    pub async fn member_user_ids(&self, room_id: &str, membership: Membership) -> Result<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT user_id FROM chat_memberships WHERE room_id = $1 AND membership = $2 ORDER BY user_id",
        )
        .bind(room_id)
        .bind(membership.as_str())
        .fetch_all(&self.db)
        .await?)
    }
}
