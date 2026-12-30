use std::collections::{BTreeSet, HashSet};

use acloud::prelude::*;

use super::{Doer, ids};
use crate::category::Sorter;
use crate::mailbox::{self, Head, Kind};
use crate::spam;

impl Doer<'_> {
    fn learn(&mut self, heads: &[&Head], spam: bool) -> Result<()> {
        self.undo.learned = spam::learn(&self.me.id, heads, spam)?;
        Ok(())
    }

    pub(super) fn condemn(&mut self) -> Result<()> {
        let away = self.outside(&[Kind::Spam, Kind::Sent, Kind::Drafts])?;
        let away: Vec<Head> = away.into_iter().cloned().collect();
        let spam = self.folders.of(Kind::Spam)?.to_owned();
        if !self.by_hand {
            return self.moving(&ids(&away), &spam);
        }
        let failed: HashSet<String> = mailbox::failed(&ids(&away))?.into_iter().collect();
        let sorter = Sorter::load(self.me)?;
        sorter.meet(&away)?;
        let senders: BTreeSet<String> = away
            .iter()
            .map(|head| head.address.to_lowercase())
            .collect();
        sorter.recall(&senders.into_iter().collect::<Vec<_>>())?;
        let (mut friends, mut strangers) = (Vec::new(), Vec::new());
        for head in &away {
            if failed.contains(&head.id) {
                strangers.push(head);
            } else if !self.me.is(&head.address) {
                match sorter.knows(&head.address.to_lowercase())? {
                    true => friends.push(head),
                    false => strangers.push(head),
                }
            }
        }
        let talks = |some: &[&Head]| -> HashSet<String> {
            some.iter().map(|head| head.talk.clone()).collect()
        };
        let (with_friends, with_strangers) = (talks(&friends), talks(&strangers));
        let strange: HashSet<&String> = strangers.iter().map(|head| &head.id).collect();
        let is_meant = |head: &&Head| {
            let is_mixed = with_friends.contains(&head.talk) && with_strangers.contains(&head.talk);
            !is_mixed || strange.contains(&head.id)
        };
        let chosen = ids(away.iter().filter(is_meant));
        let known = friends.iter().copied().filter(is_meant);
        let known: BTreeSet<String> = known.map(|head| head.address.to_lowercase()).collect();
        self.undo.known = known.into_iter().collect();
        strangers.retain(|head| !failed.contains(&head.id));
        self.learn(&strangers, true)?;
        self.moving(&chosen, &spam)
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
