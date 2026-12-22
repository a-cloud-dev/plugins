use super::service::Calendars;
use crate::Result;
use crate::collections::{Kind, Target};

impl Calendars {
    pub(super) async fn target(&self, user: i64, home: &str) -> Result<Target> {
        let mut target = self.collections.target(user, Kind::Calendar, home).await?;
        if self.is_subscription(target.owner, &target.uri).await? {
            target.grants.write = false;
        }
        Ok(target)
    }
}
