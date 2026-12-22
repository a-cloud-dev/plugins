use std::net::IpAddr;

use sqlx::PgConnection;

use super::Chat;
use crate::secret::{random_token, unix_now};
use crate::{Error, Result};

const MAX_NAME_BYTES: usize = 255;
const KEY_ID_LENGTH: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct ServerName {
    pub server_name: String,
    pub is_custom: bool,
    pub locked_at: Option<i64>,
}

impl ServerName {
    pub const fn is_locked(&self) -> bool {
        self.locked_at.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningKey {
    pub key_id: String,
    pub seed: [u8; 32],
}

fn split_host_port(name: &str) -> (&str, Option<&str>) {
    if let Some(rest) = name.strip_prefix('[') {
        return match rest.split_once(']') {
            Some((host, tail)) => (host, tail.strip_prefix(':')),
            None => (rest, None),
        };
    }
    match name.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => (host, Some(port)),
        _ => (name, None),
    }
}

pub fn is_provisional_name(name: &str) -> bool {
    let (host, _) = split_host_port(name);
    host == "localhost" || host.ends_with(".localhost") || host.parse::<IpAddr>().is_ok()
}

pub fn derive_server_name(public_url: &str) -> Option<String> {
    let rest = public_url
        .trim()
        .split_once("://")
        .map_or(public_url.trim(), |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?;
    let (host, port) = split_host_port(authority);
    let host = host.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let shown = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_owned()
    };
    let name = match port {
        Some(port) if port != "80" && port != "443" && !port.is_empty() => {
            format!("{shown}:{port}")
        }
        _ => shown,
    };
    normalize_server_name(&name).ok()
}

pub(crate) fn normalize_server_name(input: &str) -> Result<String> {
    let name = input.trim().to_lowercase();
    let (host, port) = split_host_port(&name);
    let host_ok = host.parse::<IpAddr>().is_ok()
        || (!host.is_empty()
            && host.split('.').all(|label| {
                !label.is_empty()
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            }));
    let port_ok = port.is_none_or(|port| port.parse::<u16>().is_ok_and(|port| port > 0));
    if name.len() > MAX_NAME_BYTES || !host_ok || !port_ok {
        return Err(Error::invalid("server_name", "not a valid server name"));
    }
    Ok(name)
}

pub(crate) async fn lock_for_first_room(conn: &mut PgConnection) -> Result<()> {
    let row: Option<(String, Option<i64>)> =
        sqlx::query_as("SELECT server_name, locked_at FROM chat_server WHERE id = 1 FOR UPDATE")
            .fetch_optional(&mut *conn)
            .await?;
    let Some((name, locked_at)) = row else {
        return Err(Error::invalid(
            "server_name",
            "the chat server name is not set",
        ));
    };
    if locked_at.is_none() && !is_provisional_name(&name) {
        sqlx::query("UPDATE chat_server SET locked_at = $1 WHERE id = 1")
            .bind(unix_now())
            .execute(conn)
            .await?;
    }
    Ok(())
}

impl Chat {
    pub async fn server_name(&self) -> Result<Option<ServerName>> {
        Ok(
            sqlx::query_as(
                "SELECT server_name, is_custom, locked_at FROM chat_server WHERE id = 1",
            )
            .fetch_optional(&self.db)
            .await?,
        )
    }

    pub async fn ensure_server_name(&self, public_url: &str) -> Result<ServerName> {
        let derived = derive_server_name(public_url)
            .ok_or_else(|| Error::invalid("public_url", "no host to derive a server name from"))?;
        sqlx::query(
            "INSERT INTO chat_server (id, server_name) VALUES (1, $1) \
             ON CONFLICT (id) DO UPDATE SET server_name = excluded.server_name \
             WHERE NOT chat_server.is_custom AND chat_server.locked_at IS NULL \
             AND chat_server.server_name <> excluded.server_name",
        )
        .bind(&derived)
        .execute(&self.db)
        .await?;
        self.server_name().await?.ok_or(Error::NotFound)
    }

    pub async fn set_server_name(&self, name: &str) -> Result<ServerName> {
        let name = normalize_server_name(name)?;
        let updated: Option<ServerName> = sqlx::query_as(
            "INSERT INTO chat_server (id, server_name, is_custom) VALUES (1, $1, TRUE) \
             ON CONFLICT (id) DO UPDATE SET server_name = excluded.server_name, is_custom = TRUE \
             WHERE chat_server.locked_at IS NULL \
             RETURNING server_name, is_custom, locked_at",
        )
        .bind(&name)
        .fetch_optional(&self.db)
        .await?;
        updated.ok_or(Error::Locked)
    }

    pub async fn signing_key(&self) -> Result<SigningKey> {
        let mut seed = [0_u8; 32];
        rand::Rng::fill(&mut rand::rng(), &mut seed);
        let key_id = format!("ed25519:{}", random_token(KEY_ID_LENGTH));
        sqlx::query(
            "INSERT INTO chat_signing_key (id, key_id, seed, created_at) VALUES (1, $1, $2, $3) \
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&key_id)
        .bind(seed.as_slice())
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        let (key_id, stored): (String, Vec<u8>) =
            sqlx::query_as("SELECT key_id, seed FROM chat_signing_key WHERE id = 1")
                .fetch_one(&self.db)
                .await?;
        let seed = <[u8; 32]>::try_from(stored.as_slice())
            .map_err(|_| Error::invalid("signing_key", "the stored seed is damaged"))?;
        Ok(SigningKey { key_id, seed })
    }
}
