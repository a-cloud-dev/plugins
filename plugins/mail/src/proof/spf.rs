use std::cell::Cell;
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;

use super::macros::Known;
use super::{Names, Outcome};

const MOST_LOOKUPS: u32 = 10;
const MOST_EMPTY: u32 = 2;
const MOST_SERVERS: usize = 10;

pub struct Visitor<'a> {
    pub ip: IpAddr,
    pub sender: &'a str,
    pub helo: &'a str,
}

struct Visit<'a, N> {
    names: &'a N,
    visitor: &'a Visitor<'a>,
    lookups: Cell<u32>,
    empty: Cell<u32>,
}

type Answer<T> = Result<T, Outcome>;

struct Spec<'a> {
    name: &'a str,
    value: Option<&'a str>,
    four: u8,
    six: u8,
}

fn length(text: Option<&str>, most: u8) -> Answer<u8> {
    let Some(text) = text else { return Ok(most) };
    let found = text.parse::<u8>().ok().filter(|found| *found <= most);
    found.ok_or(Outcome::Broken)
}

impl<'a> Spec<'a> {
    fn read(term: &'a str) -> Answer<Self> {
        let end = term.find([':', '/']).unwrap_or(term.len());
        let (name, rest) = term.split_at(end);
        let is_network = name.eq_ignore_ascii_case("ip4") || name.eq_ignore_ascii_case("ip6");
        let (rest, six) = match rest.split_once("//") {
            Some((rest, six)) if !is_network => (rest, Some(six)),
            _ => (rest, None),
        };
        let (rest, four) = match rest.rsplit_once('/') {
            Some((rest, four)) if !four.ends_with('}') => (rest, Some(four)),
            _ => (rest, None),
        };
        let is_long = name.eq_ignore_ascii_case("ip6");
        Ok(Self {
            name,
            value: rest.strip_prefix(':'),
            four: length(four, if is_long { 128 } else { 32 })?,
            six: length(six, 128)?,
        })
    }

    fn holds(&self, ip: IpAddr, other: IpAddr) -> bool {
        is_near(ip, other, if ip.is_ipv4() { self.four } else { self.six })
    }
}

fn is_near(ip: IpAddr, other: IpAddr, bits: u8) -> bool {
    match (ip, other) {
        (IpAddr::V4(one), IpAddr::V4(two)) => {
            let far = u32::from(one) ^ u32::from(two);
            far.checked_shr(32 - u32::from(bits)).unwrap_or(0) == 0
        }
        (IpAddr::V6(one), IpAddr::V6(two)) => {
            let far = u128::from(one) ^ u128::from(two);
            far.checked_shr(128 - u32::from(bits)).unwrap_or(0) == 0
        }
        _ => false,
    }
}

fn is_record(text: &str) -> bool {
    text.split(' ')
        .next()
        .is_some_and(|start| start.eq_ignore_ascii_case("v=spf1"))
}

fn is_modifier(term: &str) -> bool {
    let name = term.split_once('=').map(|(name, _)| name);
    name.is_some_and(|name| !name.contains([':', '/']))
}

impl<N: Names> Visit<'_, N> {
    fn count(&self) -> Answer<()> {
        self.lookups.set(self.lookups.get() + 1);
        match self.lookups.get() > MOST_LOOKUPS {
            true => Err(Outcome::Broken),
            false => Ok(()),
        }
    }

    fn found<T>(&self, answer: acloud::Result<Vec<T>>) -> Answer<Vec<T>> {
        let all = answer.map_err(|_| Outcome::Later)?;
        self.empty.set(self.empty.get() + u32::from(all.is_empty()));
        match self.empty.get() > MOST_EMPTY {
            true => Err(Outcome::Broken),
            false => Ok(all),
        }
    }

    fn target(&self, spec: Option<&str>, domain: &str) -> Answer<String> {
        let known = Known {
            sender: self.visitor.sender,
            domain,
            helo: self.visitor.helo,
            ip: self.visitor.ip,
        };
        let spread = spec.map_or(Some(domain.to_owned()), |spec| known.spread(spec));
        spread
            .filter(|name| !name.is_empty())
            .ok_or(Outcome::Broken)
    }

    async fn leads_here(&self, name: &str, spec: &Spec<'_>) -> Answer<bool> {
        let all = self.found(self.names.addresses(name).await)?;
        Ok(all
            .into_iter()
            .any(|other| spec.holds(self.visitor.ip, other)))
    }

    async fn fits(&self, term: &str, domain: &str) -> Answer<bool> {
        let spec = Spec::read(term)?;
        match spec.name.to_ascii_lowercase().as_str() {
            "all" => Ok(true),
            "ip4" | "ip6" => {
                let other: IpAddr = spec
                    .value
                    .and_then(|text| text.parse().ok())
                    .ok_or(Outcome::Broken)?;
                Ok(is_near(self.visitor.ip, other, spec.four))
            }
            "a" => {
                self.count()?;
                let name = self.target(spec.value, domain)?;
                self.leads_here(&name, &spec).await
            }
            "mx" => {
                self.count()?;
                let name = self.target(spec.value, domain)?;
                let servers = self.found(self.names.mx(&name).await)?;
                for server in servers.iter().take(MOST_SERVERS) {
                    if self.leads_here(server, &spec).await? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            "exists" => {
                self.count()?;
                let name = self.target(Some(spec.value.ok_or(Outcome::Broken)?), domain)?;
                Ok(!self.found(self.names.addresses(&name).await)?.is_empty())
            }
            "include" => {
                self.count()?;
                let name = self.target(Some(spec.value.ok_or(Outcome::Broken)?), domain)?;
                match self.look(name).await {
                    Outcome::Pass => Ok(true),
                    Outcome::Fail | Outcome::Soft | Outcome::Neutral => Ok(false),
                    Outcome::Later => Err(Outcome::Later),
                    Outcome::None | Outcome::Broken => Err(Outcome::Broken),
                }
            }
            "ptr" => self.count().map(|()| false),
            _ => Err(Outcome::Broken),
        }
    }

    async fn judged(&self, record: &str, domain: &str) -> Answer<Outcome> {
        let terms: Vec<&str> = record.split_ascii_whitespace().skip(1).collect();
        for term in terms.iter().filter(|term| !is_modifier(term)) {
            let (outcome, term) = match term.split_at_checked(1) {
                Some(("+", term)) => (Outcome::Pass, term),
                Some(("-", term)) => (Outcome::Fail, term),
                Some(("~", term)) => (Outcome::Soft, term),
                Some(("?", term)) => (Outcome::Neutral, term),
                _ => (Outcome::Pass, *term),
            };
            if self.fits(term, domain).await? {
                return Ok(outcome);
            }
        }
        let onward = terms.iter().find_map(|term| {
            let (name, value) = term.split_once('=')?;
            name.eq_ignore_ascii_case("redirect").then_some(value)
        });
        let Some(onward) = onward else {
            return Ok(Outcome::Neutral);
        };
        self.count()?;
        match self.look(self.target(Some(onward), domain)?).await {
            Outcome::None => Err(Outcome::Broken),
            outcome => Ok(outcome),
        }
    }

    fn look(&self, domain: String) -> Pin<Box<dyn Future<Output = Outcome> + '_>> {
        Box::pin(async move {
            let Ok(texts) = self.names.txt(&domain).await else {
                return Outcome::Later;
            };
            let mut records = texts.iter().filter(|text| is_record(text));
            match (records.next(), records.next()) {
                (None, _) => Outcome::None,
                (Some(_), Some(_)) => Outcome::Broken,
                (Some(record), None) => self
                    .judged(record, &domain)
                    .await
                    .unwrap_or_else(|broken| broken),
            }
        })
    }
}

pub async fn check<N: Names>(names: &N, visitor: &Visitor<'_>, domain: &str) -> Outcome {
    let visit = Visit {
        names,
        visitor,
        lookups: Cell::new(0),
        empty: Cell::new(0),
    };
    visit.look(domain.to_owned()).await
}
