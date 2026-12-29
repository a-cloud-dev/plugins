mod answer;
mod dots;
mod hand;
mod net;
mod route;

use std::future::Future;

use acloud::prelude::*;

use crate::wire::Way;

pub use answer::{Answer, Fate};
pub use hand::{Greeting, Talk, hand, opening};
pub use net::Internet;
pub use route::{Host, Known, order};

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Load {
    pub errand: i64,
    pub sender: String,
    pub domain: String,
    pub to: Vec<String>,
    pub size: u64,
}

pub trait Road: Way {
    fn encrypt(&mut self) -> impl Future<Output = Result<()>>;
}

pub trait Roads {
    type Road: Road;

    fn hosts(&self, domain: &str) -> impl Future<Output = Result<Known>>;
    fn open(&self, host: &str) -> impl Future<Output = Result<Self::Road>>;
}

pub trait Source {
    fn piece(&self, load: &Load, start: u64) -> impl Future<Output = Result<Vec<u8>>>;
    fn may_finish(&self) -> impl Future<Output = bool>;
}

pub async fn carry<R: Roads, S: Source>(
    roads: &R,
    source: &S,
    name: &str,
    load: &Load,
) -> Vec<Fate> {
    let hosts = match roads.hosts(&load.domain).await {
        Ok(found) => order(&load.domain, found),
        Err(_) => Err(Fate::Later("the domain could not be looked up".to_owned())),
    };
    let hosts = match hosts {
        Ok(hosts) => hosts,
        Err(fate) => return vec![fate; load.to.len()],
    };
    let mut last = Fate::Later("no mail server of the domain could be reached".to_owned());
    for host in hosts {
        for greeting in [Greeting::Encrypted, Greeting::Plain] {
            let Ok(road) = roads.open(&host).await else {
                break;
            };
            match hand(road, source, name, greeting, load).await {
                Ok(fates) => return fates,
                Err(hand::Broken::Lock) => {}
                Err(hand::Broken::Host(fate)) => {
                    last = fate;
                    break;
                }
            }
        }
    }
    vec![last; load.to.len()]
}

#[cfg(test)]
mod tests;
