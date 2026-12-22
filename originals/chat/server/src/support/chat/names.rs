use std::collections::HashMap;

use acloud_core::Cloud;
use acloud_core::chat::StoredEvent;

#[derive(Default)]
pub struct Names {
    people: HashMap<String, String>,
}

pub fn localpart(mxid: &str) -> &str {
    mxid.trim_start_matches('@')
        .split(':')
        .next()
        .unwrap_or_default()
}

impl Names {
    pub async fn load(
        cloud: &Cloud,
        mxids: impl IntoIterator<Item = &str>,
    ) -> acloud_core::Result<Self> {
        let mut wanted: Vec<String> = mxids
            .into_iter()
            .map(|mxid| localpart(mxid).to_lowercase())
            .collect();
        wanted.sort();
        wanted.dedup();
        let found = cloud.chat.user_ids_of(&wanted).await?;
        let ids: Vec<i64> = found.iter().map(|(id, _)| *id).collect();
        let shown: HashMap<i64, String> =
            cloud.chat.display_names(&ids).await?.into_iter().collect();
        let people = found
            .into_iter()
            .map(|(id, username)| {
                let name = shown.get(&id).filter(|name| !name.is_empty()).cloned();
                (username.to_lowercase(), name.unwrap_or(username))
            })
            .collect();
        Ok(Self { people })
    }

    pub fn name(&self, mxid: &str) -> String {
        let local = localpart(mxid).to_lowercase();
        self.people.get(&local).cloned().unwrap_or(local)
    }

    pub fn username(mxid: &str) -> String {
        localpart(mxid).to_lowercase()
    }
}

pub fn senders(events: &[StoredEvent]) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for event in events {
        found.push(&event.sender);
        if let Some(key) = event
            .state_key
            .as_deref()
            .filter(|key| key.starts_with('@'))
        {
            found.push(key);
        }
    }
    found
}
