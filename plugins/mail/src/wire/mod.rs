use std::future::Future;
use std::time::Duration;

use acloud::prelude::*;

pub enum More {
    Data(Vec<u8>),
    Told,
    Late,
    Gone,
}

pub trait Way {
    fn more(&mut self, wait: Duration) -> impl Future<Output = Result<More>>;
    fn send(&mut self, data: &[u8]) -> impl Future<Output = Result<()>>;

    fn in_time<T>(_: Duration, work: impl Future<Output = T>) -> impl Future<Output = Option<T>> {
        async { Some(work.await) }
    }
}

pub trait Wire: Way {
    type Person: Clone;

    fn peer(&self) -> &str;
    fn is_secure(&self) -> bool;
    fn listen(&mut self, person: &Self::Person) -> Result<()>;
    fn news(&mut self, wait: Duration) -> impl Future<Output = Result<More>>;
    fn secure(&mut self, last: &[u8]) -> impl Future<Output = Result<()>>;
    fn sign_in(&mut self, name: &str, password: &str)
    -> impl Future<Output = Result<Self::Person>>;
    fn known(&mut self);
}

#[derive(Debug, PartialEq, Eq)]
pub enum Next<T> {
    Found(T),
    TooLong,
    Late,
    Gone,
}

pub fn unbase64(text: &str) -> Option<String> {
    String::from_utf8(raw_of(text)?).ok()
}

pub fn raw_of(text: &str) -> Option<Vec<u8>> {
    let (bytes, is_broken) = mail_parser::Encoding::Base64.decode_checked(text.trim().as_bytes());
    (!is_broken).then(|| bytes.into_owned())
}

const SMALL: usize = 64;
const PATIENCE: u32 = 5_000;

pub struct Stream<W> {
    pub wire: W,
    held: Vec<u8>,
    start: usize,
    out: Vec<u8>,
    patience: u32,
}

impl<W: Way> Stream<W> {
    pub fn new(wire: W) -> Self {
        Self {
            wire,
            held: Vec::new(),
            start: 0,
            out: Vec::new(),
            patience: PATIENCE,
        }
    }

    pub fn say(&mut self, data: impl AsRef<[u8]>) {
        self.out.extend_from_slice(data.as_ref());
    }

    pub fn waiting(&self) -> usize {
        self.out.len()
    }

    pub async fn flush(&mut self) -> Result<()> {
        if self.out.is_empty() {
            return Ok(());
        }
        let out = std::mem::take(&mut self.out);
        self.wire.send(&out).await
    }

    pub fn held(&self) -> &[u8] {
        &self.held[self.start..]
    }

    pub fn used(&mut self, count: usize) {
        self.start = (self.start + count).min(self.held.len());
        if self.start == self.held.len() {
            self.held.clear();
            self.start = 0;
        }
    }

    pub async fn fill(&mut self, wait: Duration) -> Result<Next<()>> {
        self.flush().await?;
        if self.patience == 0 {
            return Ok(Next::Late);
        }
        match self.wire.more(wait).await? {
            More::Data(bytes) => {
                self.patience -= u32::from(bytes.len() < SMALL);
                self.held.drain(..self.start);
                self.start = 0;
                self.held.extend(bytes);
                Ok(Next::Found(()))
            }
            More::Told | More::Late => Ok(Next::Late),
            More::Gone => Ok(Next::Gone),
        }
    }

    pub async fn line(&mut self, most: usize, wait: Duration) -> Result<Next<Vec<u8>>> {
        let mut looked = 0;
        loop {
            let end = self.held()[looked..].iter().position(|byte| *byte == b'\n');
            if let Some(end) = end.map(|end| looked + end + 1) {
                if end > most {
                    return Ok(Next::TooLong);
                }
                let line = self.held()[..end].to_vec();
                self.used(end);
                return Ok(Next::Found(line));
            }
            looked = self.held().len();
            if looked > most {
                return Ok(Next::TooLong);
            }
            match self.fill(wait).await? {
                Next::Found(()) => {}
                Next::TooLong => return Ok(Next::TooLong),
                Next::Late => return Ok(Next::Late),
                Next::Gone => return Ok(Next::Gone),
            }
        }
    }

    pub fn forget(&mut self) {
        self.held.clear();
        self.start = 0;
    }

    pub fn calm(&mut self) {
        self.patience = PATIENCE;
    }
}

impl<W: Wire> Stream<W> {
    pub async fn secure(&mut self, last: &[u8]) -> Result<()> {
        self.flush().await?;
        self.forget();
        self.wire.secure(last).await
    }

    pub async fn line_or_news(
        &mut self,
        most: usize,
        wait: Duration,
    ) -> Result<Next<Option<Vec<u8>>>> {
        if !self.held().contains(&b'\n') {
            self.flush().await?;
            match self.wire.news(wait).await? {
                More::Data(bytes) => self.held.extend(bytes),
                More::Told => return Ok(Next::Found(None)),
                More::Late => return Ok(Next::Late),
                More::Gone => return Ok(Next::Gone),
            }
        }
        Ok(match self.line(most, wait).await? {
            Next::Found(line) => Next::Found(Some(line)),
            Next::TooLong => Next::TooLong,
            Next::Late => Next::Late,
            Next::Gone => Next::Gone,
        })
    }
}

mod line;
pub mod packed;

pub use line::Port;

#[cfg(test)]
pub mod script;
