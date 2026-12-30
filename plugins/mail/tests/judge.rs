use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};
use std::time::Instant;

use mail::letter::base64;
use mail::wire::raw_of;
use mail_auth::dkim::DomainKey;
use mail_auth::dns::{TxtRecord, TxtRecordParser};
use mail_auth::{
    AuthenticatedMessage, DkimResult, DnsCache, MessageAuthenticator, NoCache, Parameters,
    ResolverCache,
};
use rsa::pkcs8::EncodePublicKey;
use rsa::{Pkcs1v15Sign, RsaPrivateKey, RsaPublicKey};
use sha2::{Digest, Sha256};

#[derive(Default)]
struct Book(Mutex<HashMap<Box<str>, TxtRecord>>);

impl ResolverCache<Box<str>, TxtRecord> for Book {
    fn get<Q>(&self, key: &Q) -> Option<TxtRecord>
    where
        Box<str>: std::borrow::Borrow<Q>,
        Q: std::hash::Hash + Eq + ?Sized,
    {
        self.0.lock().unwrap().get(key).cloned()
    }

    fn remove<Q>(&self, key: &Q) -> Option<TxtRecord>
    where
        Box<str>: std::borrow::Borrow<Q>,
        Q: std::hash::Hash + Eq + ?Sized,
    {
        self.0.lock().unwrap().remove(key)
    }

    fn insert(&self, key: Box<str>, value: TxtRecord, _: Instant) {
        self.0.lock().unwrap().insert(key, value);
    }
}

impl DnsCache for Book {
    type Txt = Self;
    type Mx = NoCache;
    type Ipv4 = NoCache;
    type Ipv6 = NoCache;
    type Ptr = NoCache;

    fn txt(&self) -> Option<&Self> {
        Some(self)
    }

    fn mx(&self) -> Option<&NoCache> {
        None
    }

    fn ipv4(&self) -> Option<&NoCache> {
        None
    }

    fn ipv6(&self) -> Option<&NoCache> {
        None
    }

    fn ptr(&self) -> Option<&NoCache> {
        None
    }
}

pub struct Judge {
    key: RsaPrivateKey,
    book: Book,
}

impl Judge {
    pub fn new(selector: &str) -> Self {
        let key = RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 1024).unwrap();
        let public = RsaPublicKey::from(&key).to_public_key_der().unwrap();
        let public = String::from_utf8(base64(public.as_bytes())).unwrap();
        let record = format!("v=DKIM1; k=rsa; p={public}");
        let record = DomainKey::parse(record.as_bytes()).unwrap();
        let book = Book::default();
        let name = format!("{selector}._domainkey.example.org.");
        book.insert(name.into(), record.into(), Instant::now());
        Self { key, book }
    }

    pub fn sealed(&self, mail: &str) -> String {
        let at = mail.find("\r\n\tb=").expect("a signature") + 5;
        let (before, after) = mail.split_at(at);
        let end = after
            .match_indices("\r\n")
            .find(|(at, _)| !after[at + 2..].starts_with('\t'))
            .map(|(at, _)| at)
            .unwrap();
        let packed: String = after[..end].split_whitespace().collect();
        let stand_in = raw_of(&packed).unwrap();
        let mut parts = stand_in.splitn(3, |byte| *byte == b'.');
        assert_eq!(parts.next(), Some(&b"stand-in"[..]));
        let bytes = parts.nth(1).unwrap();
        let scheme = Pkcs1v15Sign::new::<Sha256>();
        let signature = self.key.sign(scheme, &Sha256::digest(bytes)).unwrap();
        let signature = String::from_utf8(base64(&signature)).unwrap();
        format!("{before}{signature}{}", &after[end..])
    }

    pub fn holds(&self, mail: &str) -> bool {
        let message = AuthenticatedMessage::parse(mail.as_bytes()).unwrap();
        let judge = MessageAuthenticator::new_system_conf().unwrap();
        let asked = Parameters::new(&message).with_cache(&self.book);
        let mut waiting = Context::from_waker(Waker::noop());
        let Poll::Ready(found) = pin!(judge.verify_dkim(asked)).poll(&mut waiting) else {
            panic!("it asked the internet");
        };
        found.len() == 1 && found[0].result() == &DkimResult::Pass
    }
}
