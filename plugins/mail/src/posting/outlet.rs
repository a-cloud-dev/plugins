use std::time::Duration;

use acloud::prelude::*;
use acloud::service::{Connection, SignIn, Trust, connect, connect_secure, within};

use super::{Departing, Posted};
use crate::abroad::{Answer, Fate, Source, Talk, opening};
use crate::connected::{OUTLET, OUTLET_PORTS, outlet_key};
use crate::wire::Port;
use crate::wire::packed::text_of;

const NAME: &str = "[127.0.0.1]";
const PATIENCE: Duration = Duration::from_secs(20);
const PREPARING: u64 = 120;
const FOR_EACH: u64 = 5;
const MOST_PREPARING: u64 = 600;
const LONGEST: Duration = Duration::from_secs(50 * 60);
const ASKS: u16 = 334;
const LETS_IN: u16 = 235;

impl From<Fate> for Posted {
    fn from(fate: Fate) -> Self {
        match fate {
            Fate::Taken => Self::Taken,
            Fate::Later(said) => Self::Later(said),
            Fate::Never(said) => Self::Refused { said, by: None },
        }
    }
}

type Step<T> = Result<T, Posted>;

fn broken<E>(_: E) -> Posted {
    Posted::Broken
}

async fn say(talk: &mut Talk<Port>, line: &str) -> Step<Answer> {
    talk.ask(line).await.map_err(broken)
}

async fn introduced(talk: &mut Talk<Port>) -> Step<Answer> {
    let known = say(talk, &format!("EHLO {NAME}")).await?;
    known.is_good().then_some(known).ok_or(Posted::Broken)
}

async fn greeted(line: Connection, is_secure: bool) -> Step<(Talk<Port>, Answer)> {
    let mut talk = Talk::new(Port::new(line, is_secure));
    if talk.heard().await.map_err(broken)?.code != 220 {
        return Err(Posted::Broken);
    }
    let known = introduced(&mut talk).await?;
    Ok((talk, known))
}

async fn locked_at_once(server: &str) -> Step<(Talk<Port>, Answer)> {
    let line = connect_secure(OUTLET, server, OUTLET_PORTS[0], Trust::Verified);
    greeted(line.within(PATIENCE).await.map_err(broken)?, true).await
}

async fn locked_later(server: &str) -> Step<(Talk<Port>, Answer)> {
    let line = connect(OUTLET, server, OUTLET_PORTS[1]).within(PATIENCE);
    let (mut talk, known) = greeted(line.await.map_err(broken)?, false).await?;
    if known.offers("STARTTLS").is_none() {
        return Err(Posted::NoWay);
    }
    if say(&mut talk, "STARTTLS").await?.code != 220 {
        return Err(Posted::Broken);
    }
    talk.stream.forget();
    let locked = talk.stream.wire.lock(Trust::Verified, PATIENCE).await;
    locked.map_err(broken)?;
    let known = introduced(&mut talk).await?;
    Ok((talk, known))
}

fn asked(answer: &Answer) -> Step<()> {
    match answer.code {
        ASKS => Ok(()),
        500..600 => Err(Posted::NoWay),
        _ => Err(Posted::Broken),
    }
}

async fn sign_in(
    talk: &mut Talk<Port>,
    known: &Answer,
    parting: &Departing,
    port: u16,
) -> Step<()> {
    let ways = known.offers("AUTH").unwrap_or_default();
    let takes = |way: &str| ways.split(' ').any(|one| one.eq_ignore_ascii_case(way));
    let form = if takes("PLAIN") {
        asked(&say(talk, "AUTH PLAIN").await?)?;
        SignIn::Plain(&parting.login)
    } else if takes("LOGIN") {
        asked(&say(talk, "AUTH LOGIN").await?)?;
        asked(&say(talk, &text_of(parting.login.as_bytes())).await?)?;
        SignIn::Login
    } else {
        return Err(Posted::NoWay);
    };
    let key = outlet_key(parting.mailbox.into(), port);
    let given = talk.stream.wire.send_secret(&key, form).await;
    given.map_err(broken)?;
    let answer = talk.heard().await.map_err(broken)?;
    match answer.code {
        LETS_IN => Ok(()),
        500..600 => Err(Posted::Password),
        _ => Err(Posted::Broken),
    }
}

async fn entered(parting: &Departing) -> Step<(Talk<Port>, Answer)> {
    let (line, port) = match locked_at_once(&parting.server).await {
        Ok(line) => (line, OUTLET_PORTS[0]),
        Err(_) => (locked_later(&parting.server).await?, OUTLET_PORTS[1]),
    };
    let (mut talk, known) = line;
    sign_in(&mut talk, &known, parting, port).await?;
    Ok((talk, known))
}

fn good(answer: &Answer) -> Step<()> {
    match answer.code {
        200..300 => Ok(()),
        400..600 => Err(answer.fate().into()),
        _ => Err(Posted::Broken),
    }
}

async fn addressed(parting: &Departing) -> Step<Talk<Port>> {
    let (mut talk, known) = entered(parting).await?;
    good(&say(&mut talk, &opening(&parting.load, &known)?).await?)?;
    for address in &parting.load.to {
        let answer = say(&mut talk, &format!("RCPT TO:<{address}>")).await?;
        good(&answer).map_err(|posted| match posted {
            Posted::Refused { said, .. } => Posted::Refused {
                said,
                by: Some(address.clone()),
            },
            posted => posted,
        })?;
    }
    Ok(talk)
}

async fn given<S: Source>(parting: &Departing, source: &S) -> Step<()> {
    let people = u64::try_from(parting.load.to.len()).unwrap_or(MOST_PREPARING);
    let time = PREPARING.saturating_add(people.saturating_mul(FOR_EACH));
    let time = Duration::from_secs(time.min(MOST_PREPARING));
    let ready = async { Ok(addressed(parting).await) };
    let mut talk = within(time, ready).await.map_err(broken)??;
    good(&talk.give(source, &parting.load).await.map_err(broken)?)?;
    talk.stream.say("QUIT\r\n");
    let _ = within(PATIENCE, talk.stream.flush()).await;
    Ok(())
}

pub async fn hand_in<S: Source>(parting: &Departing, source: &S) -> Posted {
    let work = async { Ok(given(parting, source).await) };
    match within(LONGEST, work).await {
        Ok(Ok(())) => Posted::Taken,
        Ok(Err(posted)) => posted,
        Err(_) => Posted::Broken,
    }
}

pub async fn is_there(server: &str) -> bool {
    let work =
        async { Ok(locked_at_once(server).await.is_ok() || locked_later(server).await.is_ok()) };
    within(PATIENCE, work).await.unwrap_or(false)
}
