use std::cell::Cell;

use acloud::prelude::*;
use acloud::service::SignedIn;

use crate::smtp::{Desk, Handed, Reach, Reply, Role};

thread_local! {
    static OPEN: Cell<usize> = const { Cell::new(0) };
}

const MOST_OPEN: usize = 150;

struct Place;

impl Place {
    fn take() -> Option<Self> {
        let open = OPEN.get();
        (open < MOST_OPEN).then(|| {
            OPEN.set(open + 1);
            Self
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        OPEN.set(OPEN.get().saturating_sub(1));
    }
}

struct Counter(Role);

impl Desk<SignedIn> for Counter {
    async fn may_send_as(&self, person: &SignedIn, address: &str) -> Result<bool> {
        ports::may_send_as(address.to_owned()).by(person).await
    }

    async fn reach(&self, address: &str) -> Result<Reach> {
        let found = ports::reach(address.to_owned()).await?;
        Ok(match (found, self.0) {
            (Reach::Elsewhere, Role::Sending) => Reach::Closed,
            (found, _) => found,
        })
    }

    async fn piece(&self, bytes: Vec<u8>) -> Result<String> {
        ports::piece(crate::wire::packed::text_of(&bytes)).await
    }

    async fn take(&self, by: Option<&SignedIn>, mail: Handed) -> Result<Reply> {
        let (code, text) = match by {
            Some(person) => ports::submit(mail).by(person).await?,
            None => ports::receive(mail).await?,
        };
        Ok(Reply::new(code, &text))
    }
}

#[acloud::service]
mod ports {
    use acloud::prelude::*;
    use acloud::service::Connection;

    use super::{Counter, Place};
    use crate::office::{self, Receiving};
    use crate::smtp::{Handed, Reach, Role, Session, Setup};
    use crate::store;
    use crate::wire::{Port, raw_of};

    #[step]
    pub(super) fn host() -> Result<String> {
        store::host()
    }

    #[step]
    pub(super) fn may_send_as(address: String) -> Result<bool> {
        office::may_send_as(&me()?.id, &address)
    }

    #[step]
    pub(super) fn reach(address: String) -> Result<Reach> {
        office::reach(&address)
    }

    #[step]
    pub(super) fn piece(text: String) -> Result<String> {
        let bytes = raw_of(&text).ok_or_else(|| Error::invalid("broken bytes"))?;
        Ok(store::keep_piece(&bytes)?.id)
    }

    #[step]
    pub(super) fn receive(mail: Handed) -> Result<(u16, String)> {
        let host = store::host()?;
        let reply = office::receive(&Receiving { host, mail })?;
        Ok((reply.code, reply.text))
    }

    #[step]
    pub(super) fn submit(mail: Handed) -> Result<(u16, String)> {
        let me = me()?;
        store::give(&me.id, &me.name)?;
        let reply = office::submit(&me.id, &mail)?;
        Ok((reply.code, reply.text))
    }

    async fn talk(mut client: Connection, role: Role, is_secure: bool) -> Result<()> {
        let Some(_place) = Place::take() else {
            return client.send("421 4.3.2 Too busy, try again later\r\n").await;
        };
        let setup = Setup {
            host: host().await?,
            role,
            can_secure: true,
        };
        let session = Session::new(Port::new(client, is_secure), Counter(role), setup);
        session.run().await
    }

    #[port(25, secure_later)]
    async fn smtp(client: Connection) -> Result<()> {
        talk(client, Role::Receiving, false).await
    }

    #[port(587, secure_later)]
    async fn submission(client: Connection) -> Result<()> {
        talk(client, Role::Sending, false).await
    }

    #[port(465, secure)]
    async fn submissions(client: Connection) -> Result<()> {
        talk(client, Role::Sending, true).await
    }
}
