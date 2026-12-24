use std::collections::HashSet;

use acloud::db;
use acloud::prelude::*;

use crate::category::Sorter;
use crate::deeds::{Deed, Doer};
use crate::filters;
use crate::listing::Sight;
use crate::mailbox::{self, Folders, Head, Kind, Narrow};
use crate::people::Me;
use crate::places::Place;
use crate::search::{self, Judge, parse};
use crate::spam::Nose;
use crate::tables::{Filter, Mute, Preference};

const NEWS: u32 = 100;
const FIRST: usize = 60;

fn number(head: &Head) -> i64 {
    head.id.parse().unwrap_or(0)
}

fn mutes(person: &str) -> Result<HashSet<String>> {
    let rows = Mute::query()
        .filter(Mute::PERSON.eq(person.to_owned()))
        .all()?;
    Ok(rows.into_iter().map(|row| row.thread).collect())
}

fn latest() -> Result<Vec<Head>> {
    let page = mailbox::talks(&Narrow::default(), None, 50)?;
    mailbox::heads(&page.talks)
}

fn start(row: Preference, heads: &[Head]) -> Result<()> {
    let news = mailbox::news("", 1)?;
    let newest = heads.iter().map(number).max();
    Preference {
        token: news.token,
        swept: newest.unwrap_or(0),
        ..row
    }
    .update()?;
    Ok(())
}

pub fn arm(person: &str) -> Result<()> {
    let row = crate::prefs::load(person)?;
    if row.token.is_empty() {
        start(row, &latest()?)?;
    }
    Ok(())
}

pub fn run(me: &Me, folders: &Folders, row: Preference) -> Result<bool> {
    let wanted: Vec<Filter> = filters::own(&me.id)?
        .into_iter()
        .filter(filters::needs_sorting)
        .collect();
    let muted = mutes(&me.id)?;
    let nose = Nose::load(&me.id)?;
    let has_tabs = !row.categories.is_empty() && row.layout == "tabs";
    if wanted.is_empty() && muted.is_empty() && !has_tabs && nose.is_none() {
        if !row.token.is_empty() {
            Preference {
                token: String::new(),
                ..row
            }
            .update()?;
        }
        return Ok(false);
    }
    db::save()?;
    let sorter = Sorter::load(me, folders)?;
    if row.token.is_empty() {
        let heads = latest()?;
        if has_tabs {
            sorter.meet(&heads)?;
        }
        start(row, &heads)?;
        return Ok(has_tabs && categorize(&sorter, &heads, &newest(&heads))?);
    }
    let news = mailbox::news(&row.token, NEWS)?;
    if news.token == row.token {
        return Ok(false);
    }
    let heads = mailbox::heads(&news.talks)?;
    let sent = folders.of(Kind::Sent)?;
    let fresh: Vec<&Head> = heads
        .iter()
        .filter(|head| number(head) > row.swept && !head.draft && !head.is_in(sent))
        .collect();
    if has_tabs || nose.is_some() {
        sorter.meet(fresh.iter().copied())?;
    }
    let swept = fresh.iter().map(|head| number(head)).max();
    Preference {
        token: news.token,
        swept: swept.unwrap_or(row.swept).max(row.swept),
        ..row
    }
    .update()?;
    let (bad, fresh) = match &nose {
        Some(nose) => sniff(&sorter, folders, nose, fresh)?,
        None => (Vec::new(), fresh),
    };
    act(me, folders, &bad, "spam", "")?;
    let sorted = has_tabs && categorize(&sorter, &heads, &fresh)?;
    let changed = sort(me, folders, &fresh, &wanted, &muted)? || sorted;
    Ok(changed || !bad.is_empty() || news.more)
}

fn newest(heads: &[Head]) -> Vec<&Head> {
    let mut newest: Vec<&Head> = heads.iter().filter(|head| !head.draft).collect();
    newest.sort_by_key(|head| std::cmp::Reverse(head.at));
    newest.truncate(FIRST);
    newest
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
        match head.is_in(inbox) && nose.finds(head, sorter)? {
            true => bad.push(head),
            false => kept.push(head),
        }
    }
    Ok((bad, kept))
}

fn categorize(sorter: &Sorter<'_>, heads: &[Head], fresh: &[&Head]) -> Result<bool> {
    let ids: Vec<String> = fresh.iter().map(|head| head.id.clone()).collect();
    if ids.is_empty() {
        return Ok(false);
    }
    sorter.sort(heads, &mailbox::letters(&ids)?)
}

fn sort(
    me: &Me,
    folders: &Folders,
    fresh: &[&Head],
    wanted: &[Filter],
    muted: &HashSet<String>,
) -> Result<bool> {
    let quiet: Vec<&Head> = fresh
        .iter()
        .filter(|head| muted.contains(&head.talk))
        .copied()
        .collect();
    act(me, folders, &quiet, "archive", "")?;
    if wanted.is_empty() || fresh.is_empty() {
        return Ok(!quiet.is_empty());
    }
    let sight = Sight::load(me, folders)?;
    let mut judge = Judge::new(&sight, &me.id);
    let mut changed = !quiet.is_empty();
    for filter in wanted {
        let expr = parse(&filter.conditions.0.query());
        judge.learn_labels(&expr)?;
        judge.learn_letters(&expr, fresh)?;
        let hits: Vec<&Head> = fresh
            .iter()
            .filter(|head| judge.fits(&expr, head))
            .copied()
            .collect();
        for (deed, value) in filter.actions.0.deeds() {
            if deed == "move" && folders.get(&value).is_none() {
                continue;
            }
            act(me, folders, &hits, deed, &value)?;
        }
        changed |= !hits.is_empty();
    }
    Ok(changed)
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
    let found = search::run(&sight, &me.id, &filter.conditions.0.query(), after)?;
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
