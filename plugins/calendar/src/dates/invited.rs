use acloud::Timestamp;
use acloud::prelude::*;

use super::plan::writable;
use crate::api::dates::{Invited, Reply};
use crate::ical::{self, Age, Incoming, Method, Mine, Said, Word};
use crate::invitations;
use crate::proof;
use crate::provider::{self, Batch, Key, Stored};
use crate::settings;

const ANSWERS: [(&str, Reply); 3] = [
    ("ACCEPTED", Reply::Yes),
    ("TENTATIVE", Reply::Maybe),
    ("DECLINED", Reply::No),
];

struct Own {
    address: String,
    all: Vec<String>,
}

impl Own {
    fn load() -> Result<Self> {
        let all = invitations::mine()?;
        let address = all.first().cloned().ok_or_else(Error::not_found)?;
        Ok(Self { address, all })
    }

    fn mine(&self) -> Mine<'_> {
        Mine {
            address: &self.address,
            all: &self.all,
        }
    }
}

fn held(wanted: &Incoming) -> Result<Vec<Stored>> {
    let keys: Vec<Key> = writable()?
        .iter()
        .map(|found| Key::new(&found.id, &wanted.uid))
        .collect();
    provider::get(&keys)
}

fn own_copy(wanted: &Incoming, found: Vec<Stored>, mine: &Mine<'_>) -> Result<Option<Stored>> {
    for object in found {
        if !ical::is_organized_by(&object.data, mine.all)?
            && wanted.is_of_same_organizer(&object.data)?
            && ical::invited_as(&object.data, mine)?.is_some()
        {
            return Ok(Some(object));
        }
    }
    Ok(None)
}

fn is_called_off(object: &Stored) -> Result<bool> {
    let view = ical::view(&object.data, &object.key.calendar)?;
    Ok(view.fields.status == ical::model::EventStatus::Cancelled)
}

fn reply_of(status: Option<String>) -> Option<Reply> {
    let status = status?;
    ANSWERS
        .into_iter()
        .find(|(name, _)| *name == status)
        .map(|(_, reply)| reply)
}

pub fn invitation(text: &str) -> Result<Option<Invited>> {
    let Some(wanted) = ical::incoming(text) else {
        return Ok(None);
    };
    let own = Own::load()?;
    let mine = own.mine();
    let shown = wanted.shown()?;
    let copy = own_copy(&wanted, held(&wanted)?, &mine)?;
    let data = copy.as_ref().map(|object| object.data.as_str());
    let age = data.map(|data| wanted.age(data)).transpose()?;
    let answer = data.map(|data| wanted.answer(data, &mine)).transpose()?;
    let gone = copy.as_ref().map(is_called_off).transpose()?;
    Ok(Some(Invited {
        title: shown.title,
        start: shown.start,
        end: shown.end,
        whole_day: shown.whole_day,
        repeats: shown.repeats,
        place: shown.place,
        organizer: shown.organizer,
        address: wanted.organizer.clone(),
        is_guest: wanted.invites(&mine).is_some(),
        answer: reply_of(answer.flatten()),
        called_off: wanted.method == Method::Cancel || gone == Some(true),
        outdated: age == Some(Age::Outdated),
    }))
}

fn entered(wanted: &Incoming, own: &Own, status: &str) -> Result<String> {
    let mine = own.mine();
    let found = held(wanted)?;
    let is_known = !found.is_empty();
    if let Some(object) = own_copy(wanted, found, &mine)? {
        if is_called_off(&object)? || wanted.age(&object.data)? == Age::Outdated {
            return Err(Error::invalid("this invitation is out of date"));
        }
        let data = wanted.merged(&object.data, &mine, status)?;
        Batch::new()
            .quietly()
            .replace(&object, data.clone())
            .apply()?;
        return Ok(data);
    }
    if is_known {
        return Err(Error::denied());
    }
    let home = writable()?;
    let home = home
        .first()
        .ok_or_else(|| Error::invalid("there is no calendar to write to"))?;
    let alerts = settings::mine()?.reminders_for(&home.id);
    let data = wanted.fresh(&mine, status, &alerts)?;
    Batch::new()
        .quietly()
        .add(&home.id, &wanted.uid, data.clone())
        .apply()?;
    Ok(data)
}

pub fn respond(text: &str, sender: Option<&str>, answer: &Reply) -> Result<()> {
    let wanted = ical::incoming(text).ok_or_else(|| Error::invalid("this is no invitation"))?;
    if wanted.method != Method::Request {
        return Err(Error::invalid("this event was called off"));
    }
    let own = Own::load()?;
    if wanted.invites(&own.mine()).is_none() {
        return Err(Error::denied());
    }
    if invitations::sender().is_none() {
        return Err(Error::invalid("there is no mailbox to answer from"));
    }
    provider::begin()?;
    let status = ANSWERS
        .iter()
        .find(|(_, reply)| std::mem::discriminant(reply) == std::mem::discriminant(answer))
        .map_or("TENTATIVE", |(name, _)| *name);
    let data = entered(&wanted, &own, status)?;
    proof::keep(
        &wanted.uid,
        wanted.proof.as_deref(),
        sender.unwrap_or_default(),
    )?;
    let said = Said {
        date: None,
        answer: status.to_owned(),
        word: Word::default(),
        is_same: false,
    };
    let told = invitations::reply(&data, &said);
    if told.missed.is_empty() {
        Ok(())
    } else {
        Err(Error::invalid("the organizer could not be told"))
    }
}

pub fn follow(text: &str, sender: &str) -> Result<bool> {
    let Some(wanted) = ical::incoming(text) else {
        return Ok(false);
    };
    let is_organizer = wanted.organizer.eq_ignore_ascii_case(sender.trim());
    if !is_organizer && !proof::is_trusted(&wanted.uid, wanted.proof.as_deref(), sender)? {
        return Ok(false);
    }
    let own = Own::load()?;
    let mine = own.mine();
    let Some(object) = own_copy(&wanted, held(&wanted)?, &mine)? else {
        return Ok(false);
    };
    if wanted.age(&object.data)? != Age::New {
        return Ok(false);
    }
    let next = match wanted.method {
        Method::Cancel => wanted.called_off(&object.data, Timestamp::now())?,
        _ => {
            let kept = wanted.answer(&object.data, &mine)?;
            let status = kept.as_deref().unwrap_or("NEEDS-ACTION");
            let next = wanted.merged(&object.data, &mine, status)?;
            if kept.is_some() {
                ical::keep_dates(&next, &object.data, &own.all)?
            } else {
                next
            }
        }
    };
    if next == object.data {
        return Ok(false);
    }
    Batch::new().quietly().replace(&object, next).apply()?;
    Ok(true)
}
