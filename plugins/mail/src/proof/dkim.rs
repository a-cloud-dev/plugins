use acloud::prelude::*;
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::pkcs8::DecodePublicKey;
use rsa::traits::PublicKeyParts;
use rsa::{Pkcs1v15Sign, RsaPublicKey};
use sha2::{Digest, Sha256};

use super::canon::{Form, Hash, line, name_of, text_of};
use super::tags::Tags;
use super::{Names, Outcome, is_beneath};

const FIELD: &str = "dkim-signature";
const MOST: usize = 5;
const KEY_SIZES: std::ops::RangeInclusive<usize> = 128..=512;

pub struct Signature {
    pub domain: String,
    pub body: Form,
    selector: String,
    identity: String,
    digest: Hash,
    body_hash: Vec<u8>,
    value: Vec<u8>,
    length: Option<u64>,
    until: Option<i64>,
}

fn form(text: &str) -> Option<Form> {
    match text.trim().to_ascii_lowercase().as_str() {
        "simple" => Some(Form::Simple),
        "relaxed" => Some(Form::Relaxed),
        _ => None,
    }
}

fn unsigned(field: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(field.len());
    for (index, part) in field.split(|byte| *byte == b';').enumerate() {
        if index > 0 {
            out.push(b';');
        }
        let start = match index {
            0 => part
                .iter()
                .position(|byte| *byte == b':')
                .map_or(0, |at| at + 1),
            _ => 0,
        };
        let equals = part[start..].iter().position(|byte| *byte == b'=');
        let name = equals.map(|at| part[start..start + at].trim_ascii());
        match (name, equals) {
            (Some(b"b" | b"B"), Some(at)) => out.extend_from_slice(&part[..=start + at]),
            _ => out.extend_from_slice(part),
        }
    }
    out
}

pub fn sealed(fields: &[&[u8]], named: &[String], own: &[u8], form: Form) -> Vec<u8> {
    let mut all = Vec::new();
    let mut used = vec![false; fields.len()];
    for name in named {
        let found = (0..fields.len())
            .rev()
            .find(|at| !used[*at] && name_of(fields[*at]) == *name);
        if let Some(at) = found {
            used[at] = true;
            all.extend(line(fields[at], form));
        }
    }
    let own = line(&unsigned(own), form);
    all.extend_from_slice(own.strip_suffix(b"\r\n").unwrap_or(&own));
    all
}

impl Signature {
    fn read(fields: &[&[u8]], own: &[u8]) -> Option<Self> {
        let tags = Tags::read(&text_of(own))?;
        let is_known =
            tags.get("v") == Some("1") && tags.get("a")?.eq_ignore_ascii_case("rsa-sha256");
        let named: Vec<String> = tags
            .get("h")?
            .split(':')
            .map(|name| name.trim().to_ascii_lowercase())
            .collect();
        if !is_known || !named.iter().any(|name| name == "from") {
            return None;
        }
        let forms = tags.get("c").unwrap_or("simple/simple");
        let (head, body) = forms.split_once('/').unwrap_or((forms, "simple"));
        let domain = tags.get("d")?.to_ascii_lowercase();
        let identity = tags.get("i").and_then(|text| text.rsplit_once('@'));
        let identity = identity.map_or(domain.clone(), |(_, host)| host.to_ascii_lowercase());
        let number = |name: &str| tags.get(name).map(str::parse::<u64>).transpose().ok();
        is_beneath(&identity, &domain).then_some(())?;
        Some(Self {
            selector: tags.get("s")?.to_ascii_lowercase(),
            digest: Sha256::digest(sealed(fields, &named, own, form(head)?)).into(),
            body: form(body)?,
            body_hash: tags.bytes("bh")?,
            value: tags.bytes("b")?,
            length: number("l")?,
            until: number("x")?.and_then(|time| i64::try_from(time).ok()),
            domain,
            identity,
        })
    }

    pub fn all(fields: &[&[u8]]) -> Vec<Self> {
        let own = fields.iter().filter(|field| name_of(field) == FIELD);
        own.take(MOST)
            .filter_map(|own| Self::read(fields, own))
            .collect()
    }

    fn is_signed_with(&self, record: &str) -> bool {
        let Some(tags) = Tags::read(record) else {
            return false;
        };
        let is_usable = tags.get("v").is_none_or(|kind| kind == "DKIM1")
            && tags
                .get("k")
                .is_none_or(|kind| kind.eq_ignore_ascii_case("rsa"))
            && (tags.get("h").is_none() || tags.has_word("h", "sha256"))
            && (!tags.has_word("t", "s") || self.identity == self.domain);
        let Some(key) = tags.bytes("p").filter(|key| is_usable && !key.is_empty()) else {
            return false;
        };
        let key = RsaPublicKey::from_public_key_der(&key)
            .ok()
            .or_else(|| RsaPublicKey::from_pkcs1_der(&key).ok());
        key.is_some_and(|key| {
            let scheme = Pkcs1v15Sign::new::<Sha256>();
            KEY_SIZES.contains(&key.size()) && key.verify(scheme, &self.digest, &self.value).is_ok()
        })
    }

    pub async fn check<N: Names>(&self, names: &N, body: (Hash, u64)) -> Outcome {
        let now = Timestamp::now().unix_seconds();
        let is_whole = self.length.is_none_or(|length| length == body.1);
        let is_late = self.until.is_some_and(|until| until < now);
        if !is_whole || is_late || self.body_hash != body.0 {
            return Outcome::Fail;
        }
        let name = format!("{}._domainkey.{}", self.selector, self.domain);
        match names.txt(&name).await {
            Err(_) => Outcome::Later,
            Ok(found) => match found.iter().any(|record| self.is_signed_with(record)) {
                true => Outcome::Pass,
                false => Outcome::Fail,
            },
        }
    }
}
