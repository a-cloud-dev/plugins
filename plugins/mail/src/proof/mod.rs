pub mod canon;
mod dkim;
pub mod dmarc;
mod internet;
mod macros;
pub mod spf;
pub mod tags;
mod witness;

use std::future::Future;
use std::net::IpAddr;

use acloud::prelude::*;

pub use dkim::sealed;
pub use internet::Internet;
pub use witness::{Seen, Witness, fields};

pub trait Names {
    fn txt(&self, name: &str) -> impl Future<Output = Result<Vec<String>>>;
    fn mx(&self, domain: &str) -> impl Future<Output = Result<Vec<String>>>;
    fn addresses(&self, name: &str) -> impl Future<Output = Result<Vec<IpAddr>>>;
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outcome {
    #[default]
    None,
    Pass,
    Fail,
    Soft,
    Neutral,
    Broken,
    Later,
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wish {
    #[default]
    Nothing,
    Quarantine,
    Reject,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Proof {
    pub from: String,
    pub spf: Outcome,
    pub dkim: Outcome,
    pub dmarc: Outcome,
    pub wish: Wish,
    pub mailed: String,
    pub signed: String,
}

pub struct Claim<'a> {
    pub ip: Option<IpAddr>,
    pub helo: &'a str,
    pub sender: &'a str,
}

impl<'a> Claim<'a> {
    pub fn new(peer: &str, helo: &'a str, sender: &'a str) -> Self {
        let ip = peer.parse::<IpAddr>().ok();
        Self {
            ip: ip.map(|ip| ip.to_canonical()),
            helo,
            sender,
        }
    }
}

fn is_beneath(name: &str, domain: &str) -> bool {
    name == domain
        || name
            .strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
}

impl Outcome {
    fn word(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Soft => "softfail",
            Self::Neutral => "neutral",
            Self::Broken => "permerror",
            Self::Later => "temperror",
        }
    }
}

impl Proof {
    pub fn is_forged(&self) -> bool {
        self.dmarc == Outcome::Fail && self.wish != Wish::Nothing
    }

    pub fn has_failed(&self) -> bool {
        self.dmarc == Outcome::Fail || (self.spf == Outcome::Fail && self.dkim != Outcome::Pass)
    }

    pub fn is_certain(&self) -> bool {
        let is_its_own = |outcome: Outcome, domain: &str| {
            outcome == Outcome::Pass
                && domain.contains('.')
                && (is_beneath(domain, &self.from) || is_beneath(&self.from, domain))
        };
        match self.dmarc {
            _ if self.from.is_empty() => false,
            Outcome::Pass => true,
            Outcome::None => {
                is_its_own(self.spf, &self.mailed) || is_its_own(self.dkim, &self.signed)
            }
            _ => false,
        }
    }

    pub fn is_open(&self) -> bool {
        let is_known = |one: Outcome| matches!(one, Outcome::Pass | Outcome::Later);
        !is_known(self.spf) && !is_known(self.dkim)
    }

    pub fn line(&self, host: &str) -> String {
        format!(
            "Authentication-Results: {host};\r\n\tspf={} smtp.mailfrom={};\r\n\tdkim={} header.d={};\r\n\tdmarc={} header.from={}\r\n",
            self.spf.word(),
            shown(&self.mailed),
            self.dkim.word(),
            shown(&self.signed),
            self.dmarc.word(),
            shown(&self.from),
        )
    }
}

fn shown(domain: &str) -> &str {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b".-_".contains(&byte);
    match !domain.is_empty() && domain.bytes().all(is_plain) {
        true => domain,
        false => "unknown",
    }
}

async fn mailed<N: Names>(names: &N, claim: &Claim<'_>) -> (Outcome, String) {
    let helo = claim.helo.to_ascii_lowercase();
    let domain = match claim.sender.rsplit_once('@') {
        Some((_, domain)) => domain.to_ascii_lowercase(),
        None => helo.clone(),
    };
    let sender = match claim.sender.is_empty() {
        true => format!("postmaster@{domain}"),
        false => claim.sender.to_owned(),
    };
    let Some(ip) = claim.ip.filter(|_| domain.contains('.')) else {
        return (Outcome::None, domain);
    };
    let visitor = spf::Visitor {
        ip,
        sender: &sender,
        helo: &helo,
    };
    (spf::check(names, &visitor, &domain).await, domain)
}

pub async fn prove<N: Names>(names: &N, claim: &Claim<'_>, seen: &Seen) -> Proof {
    let (spf, mailed) = mailed(names, claim).await;
    let mut signed: Vec<&str> = Vec::new();
    let mut dkim = Outcome::None;
    for (signature, body) in &seen.signatures {
        let outcome = signature.check(names, *body).await;
        if outcome == Outcome::Pass {
            signed.push(&signature.domain);
        }
        if dkim != Outcome::Pass && dkim != Outcome::Later || outcome == Outcome::Pass {
            dkim = outcome;
        }
    }
    let from = seen.from.clone().unwrap_or_default();
    let nearest = signed.iter().find(|one| **one == from).or(signed.first());
    let mut proof = Proof {
        signed: nearest.map(|one| (*one).to_owned()).unwrap_or_default(),
        from,
        spf,
        dkim,
        mailed,
        ..Proof::default()
    };
    if proof.from.is_empty() {
        return proof;
    }
    match dmarc::find(names, &proof.from).await {
        Err(_) => proof.dmarc = Outcome::Later,
        Ok(None) => {}
        Ok(Some(rule)) => {
            let is_mailed = (spf == Outcome::Pass).then_some(proof.mailed.as_str());
            proof.dmarc = rule.judge(&proof.from, is_mailed, &signed);
            proof.wish = rule.wish;
            let is_unsure = spf == Outcome::Later || dkim == Outcome::Later;
            if proof.dmarc == Outcome::Fail && is_unsure {
                proof.dmarc = Outcome::Later;
            }
        }
    }
    proof
}

#[cfg(test)]
mod tests;
