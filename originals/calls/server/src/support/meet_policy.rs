use acloud_core::calls::Room;
use laravel::auth::policy;

use crate::support::Account;

pub struct RoomPolicy;

#[policy]
impl RoomPolicy {
    pub fn host(account: &Account, room: &Room) -> bool {
        account.user.id == room.owner_id
    }
}
