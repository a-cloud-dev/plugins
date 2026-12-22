use acloud_api::MailRef;
use acloud_core::{Cloud, Error};
use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::Response;
use futures_util::StreamExt;
use laravel::http::client::Client;
use laravel::prelude::*;
use url::Url;

use crate::http::Result;
use crate::identity::ssrf::NetworkPolicy;
use crate::support::Account;
use crate::support::mail_blocks::{self, Origin};
use crate::support::mail_views::{self, load};

const MAX_IMAGE_BYTES: usize = 8 << 20;
const MAX_REDIRECTS: usize = 3;

#[laravel::query]
pub struct Source {
    pub src: Option<String>,
}

fn policy() -> NetworkPolicy {
    NetworkPolicy {
        allow_private: laravel::config()
            .section::<crate::config::IdentityConfig>()
            .allow_private_networks,
    }
}

pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

async fn read(client: &Client, url: &Url) -> std::result::Result<(Option<Url>, Vec<u8>), ()> {
    let response = client
        .get(url.as_str())
        .header("accept", "image/png, image/jpeg, image/gif, image/webp")
        .stream()
        .await
        .map_err(|_| ())?;
    if response.redirect() {
        let target = response
            .header("location")
            .and_then(|location| url.join(location).ok())
            .ok_or(())?;
        return Ok((Some(target), Vec::new()));
    }
    if !response.successful() {
        return Err(());
    }
    let announced = response
        .header("content-length")
        .and_then(|length| length.parse::<usize>().ok());
    if announced.is_some_and(|length| length > MAX_IMAGE_BYTES) {
        return Err(());
    }
    let mut bytes = Vec::new();
    let mut chunks = response.chunks();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(|_| ())?;
        if bytes.len() + chunk.len() > MAX_IMAGE_BYTES {
            return Err(());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((None, bytes))
}

async fn fetch(address: &str) -> std::result::Result<(&'static str, Vec<u8>), ()> {
    let policy = policy();
    let client = policy.client_named("a.cloud-mail-images");
    let upgraded = match address.trim().strip_prefix("http://") {
        Some(rest) if !policy.allow_private => format!("https://{rest}"),
        _ => address.trim().to_owned(),
    };
    let mut current = policy.check_url(&upgraded).map_err(|_| ())?;
    for _ in 0..=MAX_REDIRECTS {
        let (next, bytes) = read(&client, &current).await?;
        match next {
            None => return sniff(&bytes).map(|kind| (kind, bytes)).ok_or(()),
            Some(target) => current = policy.check_url(target.as_str()).map_err(|_| ())?,
        }
    }
    Err(())
}

pub async fn remote(
    Authenticated(account): Authenticated<Account>,
    Params((mailbox_id, uid)): Params<(i64, i64)>,
    Query(wanted): Query<Source>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let loaded = load(&cloud, account.user.id, &MailRef { mailbox_id, uid }).await?;
    let parsed = mail_views::parsed(&loaded)?;
    let address = wanted.src.ok_or(Error::NotFound)?;
    let html = parsed.html.as_deref().ok_or(Error::NotFound)?;
    let origin = Origin {
        mailbox_id,
        uid,
        parts: &parsed.parts,
    };
    if !mail_blocks::remote_sources(html, &origin).contains(&address) {
        return Err(Error::NotFound.into());
    }
    let builder = Response::builder()
        .header(
            header::CONTENT_SECURITY_POLICY,
            "sandbox; default-src 'none'",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::REFERRER_POLICY, "no-referrer")
        .header(header::CACHE_CONTROL, "private, max-age=3600");
    let response = match fetch(&address).await {
        Ok((kind, data)) => builder
            .header(header::CONTENT_TYPE, kind)
            .body(Body::from(data)),
        Err(()) => builder.status(StatusCode::BAD_GATEWAY).body(Body::empty()),
    };
    response.map_err(|error| laravel::Error::msg(error.to_string()).into())
}
