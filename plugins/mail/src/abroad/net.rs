use std::time::Duration;

use acloud::prelude::*;
use acloud::service::dns::{self, Mx};
use acloud::service::{Trust, connect};

use super::{Host, Known, Road, Roads};
use crate::wire::Port;

const PORT: u16 = 25;
const PATIENCE: Duration = Duration::from_secs(20);
const PATIENCE_FOR_A_LOCK: Duration = Duration::from_secs(30);

pub struct Internet;

impl Road for Port {
    async fn encrypt(&mut self) -> Result<()> {
        self.lock(Trust::Any, PATIENCE_FOR_A_LOCK).await
    }
}

impl Roads for Internet {
    type Road = Port;

    async fn hosts(&self, domain: &str) -> Result<Known> {
        let found = dns::mx(domain).within(PATIENCE).await?;
        Ok(match found {
            Some(Mx::TakesNone) => Known::Closed,
            Some(Mx::Servers(all)) => Known::Hosts(
                all.into_iter()
                    .map(|one| Host {
                        preference: one.preference,
                        name: one.name,
                    })
                    .collect(),
            ),
            None => match dns::addresses(domain).within(PATIENCE).await? {
                Some(_) => Known::Itself,
                None => Known::Nowhere,
            },
        })
    }

    async fn open(&self, host: &str) -> Result<Port> {
        let client = connect("delivery", host, PORT).within(PATIENCE).await?;
        Ok(Port::new(client, false))
    }
}
