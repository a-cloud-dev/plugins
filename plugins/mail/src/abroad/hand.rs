use std::future::Future;
use std::time::Duration;

use acloud::service::within;

use super::answer::{Answer, answer};
use super::dots::Dots;
use super::{Fate, Load, Road, Source};
use crate::wire::Stream;

const PATIENCE: Duration = Duration::from_secs(120);
const PATIENCE_A_PIECE: Duration = Duration::from_secs(300);
const PATIENCE_AT_THE_END: Duration = Duration::from_secs(600);

fn late() -> Fate {
    Fate::Later("the other server did not answer in time".to_owned())
}

async fn in_time<T>(
    longest: Duration,
    work: impl Future<Output = Result<T, Fate>>,
) -> Result<T, Fate> {
    let work = async { Ok(work.await) };
    within(longest, work).await.unwrap_or_else(|_| Err(late()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Greeting {
    Encrypted,
    Plain,
}

pub enum Broken {
    Lock,
    Host(Fate),
}

impl From<Fate> for Broken {
    fn from(fate: Fate) -> Self {
        Self::Host(match fate {
            Fate::Never(reason) | Fate::Later(reason) => Fate::Later(reason),
            Fate::Taken => Fate::Later("the other server gave an odd answer".to_owned()),
        })
    }
}

pub struct Talk<R> {
    pub stream: Stream<R>,
}

impl<R: Road> Talk<R> {
    pub fn new(road: R) -> Self {
        Self {
            stream: Stream::new(road),
        }
    }

    pub async fn heard(&mut self) -> Result<Answer, Fate> {
        answer(&mut self.stream, PATIENCE).await
    }

    pub async fn ask(&mut self, line: &str) -> Result<Answer, Fate> {
        self.stream.say(line);
        self.stream.say("\r\n");
        self.heard().await
    }

    async fn greet(&mut self, name: &str) -> Result<Answer, Broken> {
        let known = self.ask(&format!("EHLO {name}")).await?;
        if known.is_good() {
            return Ok(known);
        }
        let simple = self.ask(&format!("HELO {name}")).await?;
        match simple.is_good() {
            true => Ok(simple),
            false => Err(simple.fate().into()),
        }
    }

    async fn begin(&mut self, name: &str, greeting: Greeting) -> Result<Answer, Broken> {
        let welcome = self.heard().await?;
        if !welcome.is_good() {
            return Err(welcome.fate().into());
        }
        let known = self.greet(name).await?;
        if greeting == Greeting::Plain || known.offers("STARTTLS").is_none() {
            return Ok(known);
        }
        if !self.ask("STARTTLS").await?.is_good() {
            return Err(Broken::Lock);
        }
        self.stream.forget();
        if self.stream.wire.encrypt().await.is_err() {
            return Err(Broken::Lock);
        }
        self.greet(name).await
    }

    async fn pour<S: Source>(&mut self, source: &S, load: &Load) -> Result<(), Fate> {
        let broken = |_| Fate::Later("the connection broke off".to_owned());
        let mut dots = Dots::default();
        let mut place = 0;
        while place < load.size {
            let unread = |_| Fate::Later("the message could not be read".to_owned());
            let some = source.piece(load, place).await.map_err(unread)?;
            if some.is_empty() {
                return Err(Fate::Later("the message could not be read".to_owned()));
            }
            place += some.len() as u64;
            let mut out = Vec::new();
            dots.feed(&some, &mut out);
            self.stream.say(out);
            let given = async { self.stream.flush().await.map_err(broken) };
            in_time(PATIENCE_A_PIECE, given).await?;
        }
        if !source.may_finish().await {
            return Err(Fate::Later("the server is being restarted".to_owned()));
        }
        let mut out = Vec::new();
        dots.end(&mut out);
        self.stream.say(out);
        in_time(PATIENCE, async {
            self.stream.flush().await.map_err(broken)
        })
        .await
    }

    pub async fn give<S: Source>(&mut self, source: &S, load: &Load) -> Result<Answer, Fate> {
        let ready = in_time(PATIENCE, self.ask("DATA")).await?;
        if (200..300).contains(&ready.code) {
            return Err(Fate::Later(
                "the server took a mail it never got".to_owned(),
            ));
        }
        if ready.code != 354 {
            return Ok(ready);
        }
        self.pour(source, load).await?;
        let last = answer(&mut self.stream, PATIENCE_AT_THE_END);
        in_time(PATIENCE_AT_THE_END, last).await
    }
}

pub fn opening(load: &Load, known: &Answer) -> Result<String, Fate> {
    let mut line = format!("MAIL FROM:<{}>", load.sender);
    if let Some(most) = known.offers("SIZE") {
        let most = most.parse::<u64>().unwrap_or(0);
        if most > 0 && load.size > most {
            return Err(Fate::Never(
                "the message is larger than the other server takes".to_owned(),
            ));
        }
        line.push_str(&format!(" SIZE={}", load.size));
    }
    if known.offers("8BITMIME").is_some() {
        line.push_str(" BODY=8BITMIME");
    }
    Ok(line)
}

fn or_later(answered: Result<Answer, Fate>) -> Fate {
    answered.map_or_else(|fate| fate, |answer| answer.fate())
}

pub async fn hand<R: Road, S: Source>(
    road: R,
    source: &S,
    name: &str,
    greeting: Greeting,
    load: &Load,
) -> Result<Vec<Fate>, Broken> {
    let mut talk = Talk::new(road);
    let known = talk.begin(name, greeting).await?;
    let all = |fate: Fate| Ok(vec![fate; load.to.len()]);
    let opening = match opening(load, &known) {
        Ok(opening) => opening,
        Err(fate) => return all(fate),
    };
    let sender = or_later(talk.ask(&opening).await);
    if sender != Fate::Taken {
        return all(sender);
    }
    let mut fates = Vec::with_capacity(load.to.len());
    for address in &load.to {
        fates.push(or_later(talk.ask(&format!("RCPT TO:<{address}>")).await));
    }
    if fates.contains(&Fate::Taken) {
        let end = or_later(talk.give(source, load).await);
        for fate in &mut fates {
            if *fate == Fate::Taken {
                *fate = end.clone();
            }
        }
    }
    talk.stream.say("QUIT\r\n");
    let _ = talk.stream.flush().await;
    Ok(fates)
}
