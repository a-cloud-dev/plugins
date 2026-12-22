use super::Files;
use crate::Error;
use crate::Result;
use crate::locks::Probe;

impl Files {
    pub async fn is_locked_for(&self, user_id: i64, node_id: i64) -> Result<bool> {
        let mut locked = self.begin_locked(user_id, &[node_id]).await?;
        let state = self
            .require_unlocked(&mut locked, user_id, &[Probe::node(node_id)])
            .await;
        match state {
            Ok(()) => Ok(false),
            Err(Error::Locked) => Ok(true),
            Err(other) => Err(other),
        }
    }
}
