use acloud::mail::{self, Draft, Identity, Sending};
use acloud::prelude::*;
use acloud::{Timestamp, Uuid, blobs, log};

use crate::ical::{self, Letter, Method, Mine, Summary};
use crate::{provider, store};

const CALLED_BACK_FOR: u32 = 30;
const DECLINED: &str = "DECLINED";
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
    let mut all = provider::my_addresses()?;
    all.extend(by_mail.map(|one| format!("mailto:{}", one.address)));
    Ok(all)
}

fn heading(letter: &Letter, title: &str) -> String {
    let words = match (letter.method, letter.is_new) {
        (Method::Request, true) => "Invitation / Einladung",
        (Method::Request, false) => "Changed / Geändert",
        (Method::Cancel, _) => "Cancelled / Abgesagt",
        (Method::Reply, _) => "Answer / Antwort",
    };
    let title: String = title.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{words}: {title}")
}

fn body(summary: &Summary) -> String {
    let repeats = if summary.repeats {
        "Repeats / Wiederholt sich"
    } else {
        ""
    };
    let guests = match summary.guests.as_slice() {
        [] => String::new(),
        names => format!("Guests / Gäste: {}", names.join(", ")),
    };
    let head = [&summary.title, &summary.time, repeats, &summary.place];
    let head: Vec<&str> = head.into_iter().filter(|line| !line.is_empty()).collect();
    let parts = [
        summary.note.clone(),
        head.join("\n"),
        summary.text.clone(),
        guests,
    ];
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join("\n\n")
}

fn post(letter: &Letter, from: &Identity) -> Result<String> {
    let summary = letter.summary().ok_or_else(Error::not_found)?;
    let file = letter.file((&from.name, &from.address), Timestamp::now());
    let kind = format!(
        "text/calendar; charset=utf-8; method={}",
        letter.method.name()
    );
    let file = blobs::store(FILE, &kind, file.as_bytes())?;
    let draft = Draft::from(&from.address)
        .subject(heading(letter, &summary.title))
        .text(body(&summary))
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
    if let Some(said) = ical::said(data, &guest)?.filter(|_| !is_mine) {
        return if after.is_none() && said != DECLINED {
            replied(data, DECLINED, "")
        } else {
            Ok(Told::default())
        };
    }
    let from = sender().filter(|_| is_mine);
    Ok(letters
        .iter()
        .map(|letter| posted(letter, from.as_ref()))
        .collect())
}

fn told_ahead(owner: &str, before: Option<&str>, after: Option<&str>) -> Result<Told> {
    let now = Timestamp::now().unix_seconds();
    let is_over = |data: &str| store::is_over(data, now);
    let nobody = ical::letters(before, after)?.is_empty();
    if nobody || before.into_iter().chain(after).all(is_over) || acloud::me()?.id != owner {
        return Ok(Told::default());
    }
    let is_mine = match after.or(before) {
        Some(data) => ical::is_organized_by(data, &mine()?)?,
        None => false,
    };
    if is_mine {
        told(before, after)
    } else {
        Ok(Told::default())
    }
}

fn unless_broken(told: Result<Told>) -> Told {
    told.unwrap_or_else(|error| {
        log::warn!("nobody was told by mail: {}", error.message());
        Told::default()
    })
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

fn replied(data: &str, status: &str, note: &str) -> Result<Told> {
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
    let letter = ical::reply(data, &all, &from.address, (status, note))?;
    if letter.to.is_empty() {
        return Ok(Told::default());
    }
    Ok(posted(&letter, Some(&from)))
}

pub fn reply(data: &str, status: &str, note: &str) -> Told {
    unless_broken(replied(data, status, note))
}
