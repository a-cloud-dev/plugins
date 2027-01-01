use std::collections::{BTreeSet, HashSet};

use acloud::prelude::*;

use super::rest::Judged;
use super::{Doer, ids};
use crate::category::Sorter;
use crate::mailbox::{self, Head, Kind, Marks};
use crate::spam;
use crate::undo::Undo;

impl Doer<'_> {
    fn learn(&mut self, heads: &[&Head], spam: bool) -> Result<()> {
        self.undo.learned = spam::learn(&self.me.id, heads, spam)?;
        Ok(())
    }

    pub(super) fn condemn(&mut self) -> Result<Judged> {
        let away = self.away()?;
        if !self.by_hand {
            let spam = self.folders.of(Kind::Spam)?.to_owned();
            return self.moving(&ids(&away), &spam).map(|()| Judged::default());
        }
        let failed: HashSet<String> = mailbox::failed(&ids(&away))?.into_iter().collect();
        let judged = self.judge(&away, &failed)?;
        let strangers = self.part(&away, &failed, &judged)?;
        if !judged.is_silent {
            self.learn(&strangers, true)?;
        }
        Ok(judged)
    }

    pub(super) fn condemn_rest(mut self, judged: &Judged) -> Result<Undo> {
        let away = self.away()?;
        let failed: HashSet<String> = mailbox::failed(&ids(&away))?.into_iter().collect();
        self.part(&away, &failed, judged)?;
        Ok(self.undo)
    }

    fn away(&self) -> Result<Vec<Head>> {
        let away = self.outside(&[Kind::Spam, Kind::Sent, Kind::Drafts])?;
        Ok(away.into_iter().cloned().collect())
    }

    fn judge(&self, away: &[Head], failed: &HashSet<String>) -> Result<Judged> {
        let sure = away.iter().filter(|head| !failed.contains(&head.id));
        let mut senders: BTreeSet<(String, String)> = sure
            .map(|head| (head.talk.clone(), head.address.to_lowercase()))
            .collect();
        if self.is_cut {
            let talks: BTreeSet<String> = away.iter().map(|head| head.talk.clone()).collect();
            let but: Vec<&str> = [Kind::Spam, Kind::Sent, Kind::Drafts]
                .into_iter()
                .map(|kind| self.folders.of(kind))
                .collect::<Result<_>>()?;
            senders.extend(mailbox::senders(
                &talks.into_iter().collect::<Vec<_>>(),
                &but,
            )?);
        }
        senders.retain(|(_, address)| !self.me.is(address));
        let addresses: BTreeSet<String> = senders.iter().map(|(_, one)| one.clone()).collect();
        let addresses: Vec<String> = addresses.into_iter().collect();
        let sorter = Sorter::load(self.me)?;
        sorter.ask(&addresses)?;
        sorter.recall(&addresses)?;
        let (mut known, mut with_friends) = (BTreeSet::new(), BTreeSet::new());
        let forged = away.iter().filter(|head| failed.contains(&head.id));
        let mut with_strangers: BTreeSet<String> = forged.map(|head| head.talk.clone()).collect();
        for (talk, address) in senders {
            if sorter.knows(&address)? {
                with_friends.insert(talk);
                known.insert(address);
            } else {
                with_strangers.insert(talk);
            }
        }
        Ok(Judged {
            mixed: with_friends
                .intersection(&with_strangers)
                .cloned()
                .collect(),
            known: known.into_iter().collect(),
            is_silent: sorter.is_silent(),
        })
    }

    fn part<'h>(
        &mut self,
        away: &'h [Head],
        failed: &HashSet<String>,
        judged: &Judged,
    ) -> Result<Vec<&'h Head>> {
        let known: HashSet<&String> = judged.known.iter().collect();
        let mixed: HashSet<&String> = judged.mixed.iter().collect();
        let is_friend = |head: &Head| known.contains(&head.address.to_lowercase());
        let is_forged = |head: &Head| failed.contains(&head.id);
        let is_strange =
            |head: &Head| is_forged(head) || !(self.me.is(&head.address) || is_friend(head));
        let chosen: Vec<&Head> = away
            .iter()
            .filter(|head| !mixed.contains(&head.talk) || is_strange(head))
            .collect();
        let friends = chosen
            .iter()
            .filter(|head| !is_strange(head) && is_friend(head));
        let friends: Vec<&Head> = friends.copied().collect();
        let unsure = mailbox::unsure(&ids(friends.iter().copied()))?;
        let friends = friends.iter().filter(|head| !unsure.contains(&head.id));
        let friends: BTreeSet<String> = friends.map(|head| head.address.to_lowercase()).collect();
        let strangers = chosen
            .iter()
            .filter(|head| is_strange(head) && !is_forged(head));
        let strangers: Vec<&Head> = strangers.copied().collect();
        let chosen = ids(chosen.iter().copied());
        self.undo.known = friends.into_iter().collect();
        let spam = self.folders.of(Kind::Spam)?.to_owned();
        self.moving(&chosen, &spam)?;
        if judged.is_silent {
            let marks = Marks {
                add: spam::guess(true),
                ..Marks::default()
            };
            self.marking(ids(strangers.iter().copied()), marks)?;
        }
        Ok(strangers)
    }

    pub(super) fn acquit(&mut self) -> Result<()> {
        if self.by_hand {
            let held = self.within(Kind::Spam)?.into_iter().cloned();
            let held: Vec<Head> = held.collect();
            let failed = mailbox::failed(&ids(&held))?;
            let sure = held
                .iter()
                .filter(|head| !self.me.is(&head.address) && !failed.contains(&head.id));
            let sure: Vec<&Head> = sure.collect();
            self.learn(&sure, false)?;
        }
        self.move_to_inbox()
    }
}
