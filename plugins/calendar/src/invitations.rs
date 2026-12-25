use acloud::mail::{self, Draft, Identity, Sending};
use acloud::prelude::*;
use acloud::{Timestamp, Uuid, blobs, log};

use crate::api::dates;
use crate::ical::{self, Letter, Mine, Said};
use crate::tables::Signer;
use crate::words::Words;
use crate::{guests, proof, provider, reached, schedule, store};

const CALLED_BACK_FOR: u32 = 30;
const FILE: &str = "invite.ics";

#[derive(Default)]
pub struct Told {
    pub missed: Vec<String>,
    pub mails: Vec<String>,
}

impl FromIterator<Told> for Told {
    fn from_iter<I: IntoIterator<Item = Told>>(all: I) -> Self {
        all.into_iter().fold(Self::default(), |mut sum, mut one| {
            sum.missed.append(&mut one.missed);
            sum.mails.append(&mut one.mails);
            sum
        })
    }
}

fn sender_as(address: Option<&str>) -> Option<Identity> {
    let mut own = mail::identities().unwrap_or_default();
    let named = |one: &Identity| address.is_some_and(|name| one.address.eq_ignore_ascii_case(name));
    let at = own.iter().position(named);
    let at = at.or_else(|| own.iter().position(|one| one.default));
    let at = at.unwrap_or(0);
    (at < own.len()).then(|| own.swap_remove(at))
}

pub fn sender() -> Option<Identity> {
    sender_as(None)
}

pub fn mine() -> Result<Vec<String>> {
    let by_mail = mail::identities().unwrap_or_default().into_iter();
    let by_mail = by_mail.map(|one| one.address);
    let mut all = provider::my_addresses()?;
    for address in by_mail.chain(reached::mine()?) {
        let address = format!("mailto:{address}");
        if !all.iter().any(|known| known.eq_ignore_ascii_case(&address)) {
            all.push(address);
        }
    }
    Ok(all)
}

struct Written {
    subject: String,
    text: String,
    file: String,
}

fn written(letter: &Letter, from: (&str, &str)) -> Result<Written> {
    let summary = letter.summary().ok_or_else(Error::not_found)?;
    let words = Words::of(me()?.language.as_deref());
    Ok(Written {
        subject: words.heading(letter, &summary),
        text: words.body(letter, &summary, from),
        file: letter.file(from, Timestamp::now()),
    })
}

fn post(letter: &Letter, from: &Identity) -> Result<String> {
    let written = written(letter, (&from.name, &from.address))?;
    let kind = format!(
        "text/calendar; charset=utf-8; method={}",
        letter.method.name()
    );
    let file = blobs::store(FILE, &kind, written.file.as_bytes())?;
    let draft = Draft::from(&from.address)
        .subject(written.subject)
        .text(written.text)
        .attach(&file);
    let draft = letter.addresses().into_iter().fold(draft, Draft::to);
    let sent = draft.send_with(&Sending {
        undo_seconds: CALLED_BACK_FOR,
        ..Sending::key(Uuid::random().to_string())
    })?;
    Ok(sent.id)
}

fn posted(letter: &Letter, from: Option<&Identity>) -> Told {
    let missed = || Told {
        missed: letter.addresses(),
        mails: Vec::new(),
    };
    from.map_or_else(missed, |from| match post(letter, from) {
        Ok(id) => Told {
            missed: Vec::new(),
            mails: vec![id],
        },
        Err(error) => {
            log::warn!("an invitation was not sent: {}", error.message());
            missed()
        }
    })
}

fn told(before: Option<&str>, after: Option<&str>) -> Result<Told> {
    let Some(data) = after.or(before) else {
        return Ok(Told::default());
    };
    let letters = ical::letters(before, after)?;
    if letters.is_empty() && after.is_some() {
        return Ok(Told::default());
    }
    let own = mine()?;
    let is_mine = ical::is_organized_by(data, &own)?;
    let guest = Mine {
        address: "",
        all: &own,
    };
    if !is_mine && ical::said(data, &guest)?.is_some() {
        return answered(before, after);
    }
    let from = sender().filter(|_| is_mine);
    let is_me = |guest: &String| own.iter().any(|mine| mine.eq_ignore_ascii_case(guest));
    let signer = from.as_ref().map(|_| Signer::load()).transpose()?;
    letters
        .into_iter()
        .filter_map(|mut letter| {
            letter.to.retain(|guest| !is_me(guest));
            (!letter.to.is_empty()).then_some(letter)
        })
        .map(|mut letter| {
            if let Some((signer, guest)) = signer.as_ref().zip(letter.to.first()) {
                letter.proof = Some(signer.proof(&letter.uid(), guest)?);
            }
            if letter.is_new {
                guests::remember(&letter.guests())?;
            }
            Ok(posted(&letter, from.as_ref()))
        })
        .collect()
}

fn told_ahead(owner: &str, before: Option<&str>, after: Option<&str>) -> Result<Told> {
    let now = Timestamp::now().unix_seconds();
    let is_over = |data: &str| store::is_over(data, now);
    let Some(data) = after.or(before) else {
        return Ok(Told::default());
    };
    if before.into_iter().chain(after).all(is_over) || me()?.id != owner {
        return Ok(Told::default());
    }
    if ical::is_organized_by(data, &mine()?)? {
        return told(before, after);
    }
    match before {
        Some(before) if schedule::is_organized_outside(owner, data)? => {
            answered(Some(before), after)
        }
        _ => Ok(Told::default()),
    }
}

fn answered(before: Option<&str>, after: Option<&str>) -> Result<Told> {
    let Some(before) = before else {
        return Ok(Told::default());
    };
    let own = mine()?;
    let changes = ical::answers_between(before, after, &own)?;
    let told = changes.iter().map(|said| {
        let newer = after.filter(|data| ical::has_date(data, said.date.as_deref()));
        replied(newer.unwrap_or(before), said)
    });
    told.collect()
}

fn unless_broken(told: Result<Told>) -> Told {
    told.unwrap_or_else(|error| {
        log::warn!("nobody was told by mail: {}", error.message());
        Told::default()
    })
}

pub fn unreached(before: Option<&str>, after: Option<&str>) -> Result<Vec<String>> {
    let letters = ical::letters(before, after)?;
    Ok(letters.iter().flat_map(Letter::addresses).collect())
}

pub fn tell(before: Option<&str>, after: Option<&str>) -> Told {
    unless_broken(told(before, after))
}

pub fn tell_ahead(owner: &str, before: Option<&str>, after: Option<&str>) {
    unless_broken(told_ahead(owner, before, after));
}

pub fn called_back(mails: &[String]) -> bool {
    let gone = mails.iter().filter(|id| mail::cancel(id).is_ok()).count();
    !mails.is_empty() && gone == mails.len()
}

fn replied(data: &str, said: &Said) -> Result<Told> {
    let all = mine()?;
    let own = Mine {
        address: "",
        all: &all,
    };
    let invited = ical::invited_as(data, &own)?;
    let Some(from) = sender_as(invited.as_deref()) else {
        return Ok(Told {
            missed: ical::organizer(data)?.into_iter().collect(),
            mails: Vec::new(),
        });
    };
    let named = invited.filter(|address| ical::is_mail(address));
    let named = named.as_deref().unwrap_or(&from.address);
    let mut letter = ical::reply(data, &all, named, said)?;
    if letter.to.is_empty() {
        return Ok(Told::default());
    }
    letter.proof = proof::given(&letter.uid())?;
    Ok(posted(&letter, Some(&from)))
}

pub fn reply_to_send(data: &str, said: &Said) -> Result<dates::Letter> {
    let all = mine()?;
    let own = Mine {
        address: "",
        all: &all,
    };
    let from = ical::invited_as(data, &own)?.ok_or_else(Error::denied)?;
    let mut letter = ical::reply(data, &all, &from, said)?;
    letter.proof = proof::given(&letter.uid())?;
    let to = letter.addresses().into_iter().next();
    let written = written(&letter, (&me()?.name, &from))?;
    Ok(dates::Letter {
        to: to.ok_or_else(Error::not_found)?,
        from,
        subject: written.subject,
        text: written.text,
        calendar: written.file,
    })
}

pub fn reply(data: &str, said: &Said) -> Told {
    unless_broken(replied(data, said))
}
