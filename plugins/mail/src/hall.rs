use std::cell::Cell;

use acloud::prelude::*;
use acloud::service::Connection;

use crate::gate::ports;
use crate::imap;
use crate::running::Counter;
use crate::smtp::{Role, Session, Setup};
use crate::wire::Port;

const MOST_MAILS: usize = 100;
const MOST_PROGRAMS: usize = 400;

thread_local! {
    static OPEN: [Cell<usize>; 2] = const { [Cell::new(0), Cell::new(0)] };
}

#[derive(Clone, Copy)]
enum Hall {
    Mails,
    Programs,
}

struct Place(Hall);

impl Place {
    fn take(hall: Hall) -> Option<Self> {
        let most = match hall {
            Hall::Mails => MOST_MAILS,
            Hall::Programs => MOST_PROGRAMS,
        };
        OPEN.with(|open| {
            let open = &open[hall as usize];
            (open.get() < most).then(|| {
                open.set(open.get() + 1);
                Self(hall)
            })
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        OPEN.with(|open| {
            let open = &open[self.0 as usize];
            open.set(open.get().saturating_sub(1));
        });
    }
}

pub async fn talk(mut client: Connection, role: Role, is_secure: bool) -> Result<()> {
    let Some(_place) = Place::take(Hall::Mails) else {
        return client.send("421 4.3.2 Too busy, try again later\r\n").await;
    };
    let setup = Setup {
        host: ports::host().await?,
        role,
        can_secure: true,
    };
    let session = Session::new(Port::new(client, is_secure), Counter, setup);
    session.run().await
}

pub async fn read(mut client: Connection, is_secure: bool) -> Result<()> {
    let Some(_place) = Place::take(Hall::Programs) else {
        return client.send("* BYE too many connections\r\n").await;
    };
    imap::Session::new(Port::new(client, is_secure)).run().await
}
