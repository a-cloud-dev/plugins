use acloud_core::Cloud;
use acloud_core::calendar::Due;
use futures_util::StreamExt;
use laravel::http::client::Client;
use url::Url;

use crate::identity::ssrf::NetworkPolicy;

pub const MAX_FEED_BYTES: usize = 8 << 20;
const MAX_REDIRECTS: usize = 4;

fn policy() -> NetworkPolicy {
    NetworkPolicy {
        allow_private: laravel::config()
            .section::<crate::config::IdentityConfig>()
            .allow_private_networks,
    }
}

pub fn check(url: &str) -> Result<Url, String> {
    policy().check_url(url).map_err(|error| error.to_string())
}

async fn read(client: &Client, url: Url) -> Result<(Option<Url>, String), String> {
    let response = client
        .get(url.as_str())
        .header("accept", "text/calendar, text/plain;q=0.5, */*;q=0.1")
        .stream()
        .await
        .map_err(|error| format!("the feed could not be fetched: {error}"))?;
    if response.redirect() {
        let target = response
            .header("location")
            .and_then(|location| url.join(location).ok())
            .ok_or_else(|| "the feed redirects to an invalid address".to_owned())?;
        return Ok((Some(target), String::new()));
    }
    if !response.successful() {
        return Err(format!(
            "the feed answered with status {}",
            response.status().as_u16()
        ));
    }
    let announced = response
        .header("content-length")
        .and_then(|length| length.parse::<usize>().ok());
    if announced.is_some_and(|length| length > MAX_FEED_BYTES) {
        return Err("the feed is too large".to_owned());
    }
    let mut bytes = Vec::new();
    let mut chunks = response.chunks();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(|error| format!("the feed could not be read: {error}"))?;
        if bytes.len() + chunk.len() > MAX_FEED_BYTES {
            return Err("the feed is too large".to_owned());
        }
        bytes.extend_from_slice(&chunk);
    }
    String::from_utf8(bytes)
        .map(|text| (None, text))
        .map_err(|_| "the feed is not text".to_owned())
}

pub async fn fetch(url: &str) -> Result<String, String> {
    let policy = policy();
    let client = policy.client_named("a.cloud-calendar");
    let mut current = policy.check_url(url).map_err(|error| error.to_string())?;
    for _ in 0..=MAX_REDIRECTS {
        let (next, text) = read(&client, current).await?;
        match next {
            None => return Ok(text),
            Some(target) => {
                current = policy
                    .check_url(target.as_str())
                    .map_err(|error| error.to_string())?
            }
        }
    }
    Err("the feed redirects too often".to_owned())
}

pub async fn pull(cloud: &Cloud, due: &Due) -> Option<String> {
    let outcome = match fetch(&due.url).await {
        Ok(text) => cloud
            .calendars
            .apply_feed(due, &text)
            .await
            .map(|_| ())
            .map_err(|error| error.to_string()),
        Err(message) => Err(message),
    };
    match outcome {
        Ok(()) => None,
        Err(message) => {
            let _ = cloud.calendars.record_feed_failure(due, &message).await;
            Some(message)
        }
    }
}

pub async fn refresh_due(cloud: &Cloud) -> acloud_core::Result<usize> {
    let due = cloud.calendars.due_subscriptions(20).await?;
    for item in &due {
        pull(cloud, item).await;
    }
    Ok(due.len())
}
