use std::net::IpAddr;
use std::time::Duration;

use acloud::prelude::*;
use acloud::service::dns::{self, Mx};

use super::Names;

const PATIENCE: Duration = Duration::from_secs(8);

pub struct Internet;

impl Names for Internet {
    async fn txt(&self, name: &str) -> Result<Vec<String>> {
        let found = dns::txt(name).within(PATIENCE).await?;
        Ok(found.into_iter().flatten().collect())
    }

    async fn mx(&self, domain: &str) -> Result<Vec<String>> {
        let found = dns::mx(domain).within(PATIENCE).await?;
        Ok(match found {
            Some(Mx::Servers(all)) => all.into_iter().map(|one| one.name).collect(),
            _ => Vec::new(),
        })
    }

    async fn addresses(&self, name: &str) -> Result<Vec<IpAddr>> {
        let found = dns::addresses(name).within(PATIENCE).await?;
        Ok(found.into_iter().flatten().collect())
    }
}
