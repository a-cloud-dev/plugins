use std::collections::HashSet;
use std::slice;

use acloud::db;
use acloud::log;
use acloud::prelude::*;

use crate::category::Sorter;
use crate::deeds::{Deed, Doer};
use crate::filters;
use crate::forwarding::Forwarder;
use crate::listing::Sight;
use crate::mailbox::{self, Folders, Head, Kind};
use crate::notices;
use crate::people::Me;
use crate::places::Place;
use crate::search::{self, Judge, parse};
use crate::spam::{self, Nose};
use crate::store::Added;
use crate::tables::{Filter, Mute};
use crate::undo::{Moved, Undo};
use crate::wishes;

fn mutes(person: &str) -> Result<HashSet<String>> {
    let rows = Mute::query()
        .filter(Mute::PERSON.eq(person.to_owned()))
        .all()?;
    Ok(rows.into_iter().map(|row| row.thread).collect())
}

fn place(added: &Added) -> Result<()> {
    let me = Me::load()?;
    let folders = Folders::load()?;
    let id = added.letter.to_string();
    let heads = mailbox::heads(&[added.talk.to_string()])?;
    let fresh: Vec<&Head> = heads.iter().filter(|head| head.id == id).collect();
    let sorter = Sorter::load(&me)?;
    let (bad, fresh) = sniff(&sorter, &folders, &Nose::load(&me.id)?, fresh)?;
    act(&me, &folders, &bad, "spam", "")?;
    treat(&me, &folders, &sorter, &heads, &fresh)?;
    notices::send(&me, &folders, &id)
}

fn treat(
    me: &Me,
    folders: &Folders,
    sorter: &Sorter<'_>,
    heads: &[Head],
    fresh: &[&Head],
) -> Result<()> {
    categorize(sorter, heads, fresh)?;
    let wanted: Vec<Filter> = filters::own(&me.id)?
        .into_iter()
        .filter(filters::needs_sorting)
        .collect();
    let mut forwarder = Forwarder::load(&me.id)?;
    let spam = folders.of(Kind::Spam)?;
    let passable: Vec<&Head> = fresh
        .iter()
        .filter(|head| !head.is_in(spam))
        .copied()
        .collect();
    for head in &passable {
        forwarder.note_everything(&head.id);
    }
    for (head, to) in sort(me, folders, fresh, &wanted, &mutes(&me.id)?)? {
        if passable.iter().any(|one| one.id == head) {
            forwarder.note(&head, &to);
        }
    }
    forwarder.send()
}

fn bring_back(me: &Me, folders: &Folders, sorter: &Sorter<'_>, head: &Head) -> Result<()> {
    let spam = folders.of(Kind::Spam)?;
    let held = mailbox::alone(&head.id)?;
    let Some(head) = held.filter(|head| head.is_in(spam) && spam::is_guessed(head)) else {
        return Ok(());
    };
    spam::settle([&head])?;
    let messages = vec![head.id.clone()];
    mailbox::move_to(&messages, folders.of(Kind::Inbox)?)?;
    if spam::is_pressed(&head) {
        let moved = vec![Moved {
            folder: spam.to_owned(),
            messages,
        }];
        return wishes::follow(
            &me.id,
            &Undo {
                moved,
                ..Undo::default()
            },
        );
    }
    let heads = mailbox::heads(slice::from_ref(&head.talk))?;
    let fresh: Vec<&Head> = heads.iter().filter(|one| one.id == head.id).collect();
    treat(me, folders, sorter, &heads, &fresh)?;
    notices::send(me, folders, &head.id)
}

pub fn release(me: &Me, folders: &Folders) -> Result<()> {
    let wrong = spam::wrongly_guessed(me, folders)?;
    db::save()?;
    if wrong.is_empty() {
        return Ok(());
    }
    let sorter = Sorter::load(me)?;
    sorter.meet(&wrong)?;
    for head in &wrong {
        if let Err(error) = db::attempt(|| bring_back(me, folders, &sorter, head)) {
            log::error!("a mail of somebody known stays in spam: {error}");
        }
    }
    db::save()
}

pub fn arrived(person: &str, added: &Added) -> Result<()> {
    let placed = db::attempt(|| mailbox::on_behalf_of(person, || place(added)));
    if let Err(error) = placed {
        log::error!("a new mail stays where it is, unsorted: {error}");
    }
    Ok(())
}

type Split<'h> = (Vec<&'h Head>, Vec<&'h Head>);

fn sniff<'h>(
    sorter: &Sorter<'_>,
    folders: &Folders,
    nose: &Nose,
    fresh: Vec<&'h Head>,
) -> Result<Split<'h>> {
    let inbox = folders.of(Kind::Inbox)?;
    let (mut bad, mut kept) = (Vec::new(), Vec::new());
    for head in fresh {
        match head.is_in(inbox) && nose.finds(head, sorter, folders)? {
            true => bad.push(head),
            false => kept.push(head),
        }
    }
    Ok((bad, kept))
}

fn categorize(sorter: &Sorter<'_>, heads: &[Head], fresh: &[&Head]) -> Result<()> {
    let ids: Vec<String> = fresh.iter().map(|head| head.id.clone()).collect();
    if ids.is_empty() {
        return Ok(());
    }
    sorter.sort(heads, &mailbox::letters(&ids)?).map(|_| ())
}

fn sort(
    me: &Me,
    folders: &Folders,
    fresh: &[&Head],
    wanted: &[Filter],
    muted: &HashSet<String>,
) -> Result<Vec<(String, String)>> {
    let quiet: Vec<&Head> = fresh
        .iter()
        .filter(|head| muted.contains(&head.talk))
        .copied()
        .collect();
    act(me, folders, &quiet, "archive", "")?;
    let mut passed = Vec::new();
    if wanted.is_empty() || fresh.is_empty() {
        return Ok(passed);
    }
    let sight = Sight::load(me, folders)?;
    let mut judge = Judge::new(&sight, &me.id);
    for filter in wanted {
        let expr = parse(&filter.conditions.0.query());
        judge.learn_labels(&expr)?;
        judge.learn_letters(&expr, fresh)?;
        let hits: Vec<&Head> = fresh
            .iter()
            .filter(|head| judge.fits(&expr, head) == Some(true))
            .copied()
            .collect();
        let forward = &filter.actions.0.forward;
        if !forward.is_empty() {
            passed.extend(hits.iter().map(|head| (head.id.clone(), forward.clone())));
        }
        for (deed, value) in filter.actions.0.deeds() {
            if deed == "move" && folders.get(&value).is_none() {
                continue;
            }
            act(me, folders, &hits, deed, &value)?;
        }
    }
    Ok(passed)
}

fn act(me: &Me, folders: &Folders, heads: &[&Head], act: &str, value: &str) -> Result<()> {
    if heads.is_empty() {
        return Ok(());
    }
    let mut talks: Vec<String> = heads.iter().map(|head| head.talk.clone()).collect();
    talks.sort_unstable();
    talks.dedup();
    let deed = Deed {
        act: act.to_owned(),
        talks,
        messages: heads.iter().map(|head| head.id.clone()).collect(),
        place: String::new(),
        value: value.to_owned(),
    };
    Doer::new(me, folders, &deed)?.run(&deed).map(|_| ())
}

#[data]
pub struct Applied {
    pub changed: u32,
    pub next: Option<String>,
}

pub fn apply(me: &Me, folders: &Folders, id: Id, after: Option<&str>) -> Result<Applied> {
    let filter = filters::get(&me.id, id)?;
    let sight = Sight::load(me, folders)?;
    let found = search::for_all(&sight, &filter.conditions.0.query(), after)?;
    let talks: Vec<String> = found.rows.iter().map(|row| row.id.clone()).collect();
    if !talks.is_empty() {
        for (act, value) in filter.actions.0.deeds() {
            let deed = Deed {
                act: act.to_owned(),
                talks: talks.clone(),
                messages: Vec::new(),
                place: Place::Inbox.name(),
                value,
            };
            Doer::new(me, folders, &deed)?.run(&deed)?;
        }
    }
    Ok(Applied {
        changed: u32::try_from(talks.len()).unwrap_or(u32::MAX),
        next: found.next,
    })
}
