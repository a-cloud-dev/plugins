use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::service::{Connection, Heard, SignIn, SignedIn, Trust, within};

use super::{More, Way, Wire};

const MOST_AT_ONCE: usize = 64 * 1024;

pub struct Port {
    client: Connection,
    is_secure: bool,
}

impl Port {
    pub fn new(client: Connection, is_secure: bool) -> Self {
        Self { client, is_secure }
    }

    pub async fn lock(&mut self, trust: Trust, wait: Duration) -> Result<()> {
        self.client.encrypt(trust).within(wait).await?;
        self.is_secure = true;
        Ok(())
    }

    pub async fn send_secret(&mut self, key: &str, form: SignIn<'_>) -> Result<()> {
        self.client.send_secret(key, form).await
    }

    async fn here(&mut self, count: usize) -> Option<Vec<u8>> {
        let mut asked = pin!(self.client.bytes(count));
        poll_fn(|context| match asked.as_mut().poll(context) {
            Poll::Ready(Ok(found)) => Poll::Ready(found),
            _ => Poll::Ready(None),
        })
        .await
    }
}

impl Way for Port {
    async fn more(&mut self, wait: Duration) -> Result<More> {
        let mut found = match self.client.bytes(1).within(wait).await {
            Ok(Some(first)) => first,
            Ok(None) => return Ok(More::Gone),
            Err(error) if error.kind() == ErrorKind::Limit => return Ok(More::Late),
            Err(error) => return Err(error),
        };
        let mut count = MOST_AT_ONCE;
        while count > 0 {
            if let Some(some) = self.here(count).await {
                found.extend(some);
            }
            count /= 2;
        }
        Ok(More::Data(found))
    }

    async fn send(&mut self, data: &[u8]) -> Result<()> {
        self.client.send(data).await
    }

    async fn in_time<T>(most: Duration, work: impl Future<Output = T>) -> Option<T> {
        within(most, async { Ok(work.await) }).await.ok()
    }
}

impl Wire for Port {
    type Person = SignedIn;

    fn peer(&self) -> &str {
        self.client.peer()
    }

    fn is_secure(&self) -> bool {
        self.is_secure
    }

    fn listen(&mut self, person: &SignedIn) -> Result<()> {
        self.client.listen(&crate::gate::name_of(person.id()))
    }

    async fn news(&mut self, wait: Duration) -> Result<More> {
        match self.client.next().within(wait).await {
            Ok(Some(Heard::Line(line))) => Ok(More::Data(format!("{line}\n").into_bytes())),
            Ok(Some(_)) => Ok(More::Told),
            Ok(None) => Ok(More::Gone),
            Err(error) if error.kind() == ErrorKind::Limit => Ok(More::Late),
            Err(error) => Err(error),
        }
    }

    async fn secure(&mut self, last: &[u8]) -> Result<()> {
        self.client.secure(last).await?;
        self.is_secure = true;
        Ok(())
    }

    async fn sign_in(&mut self, name: &str, password: &str) -> Result<SignedIn> {
        self.client.sign_in(name, password).await
    }

    fn known(&mut self) {
        let _ = self.client.identified();
    }
}
