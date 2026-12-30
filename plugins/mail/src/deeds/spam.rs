use std::collections::BTreeSet;

use acloud::prelude::*;

use super::{Doer, ids};
use crate::category::Sorter;
use crate::mailbox::{self, Head, Kind};
use crate::spam;

impl Doer<'_> {
    fn learn(&mut self, heads: &[&Head], spam: bool) -> Result<()> {
        let learned = heads
            .iter()
            .map(|head| spam::learn(&self.me.id, head, spam));
        self.undo.learned = learned.collect::<Result<_>>()?;
        Ok(())
    }

    pub(super) fn condemn(&mut self) -> Result<()> {
        let away = self.outside(&[Kind::Spam, Kind::Sent, Kind::Drafts])?;
        let away: Vec<Head> = away.into_iter().cloned().collect();
        let spam = self.folders.of(Kind::Spam)?.to_owned();
        if !self.by_hand {
            return self.moving(&ids(&away), &spam);
        }
        let failed = mailbox::failed(&ids(&away))?;
        let sorter = Sorter::load(self.me, self.folders)?;
        sorter.meet(&away)?;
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
        let talks = |some: &[&Head]| -> BTreeSet<String> {
            some.iter().map(|head| head.talk.clone()).collect()
        };
        let (with_friends, with_strangers) = (talks(&friends), talks(&strangers));
        let is_mixed = |talk: &str| with_friends.contains(talk) && with_strangers.contains(talk);
        let is_strange = |head: &Head| strangers.iter().any(|one| one.id == head.id);
        let chosen = away
            .iter()
            .filter(|head| !is_mixed(&head.talk) || is_strange(head));
        let chosen = ids(chosen);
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
