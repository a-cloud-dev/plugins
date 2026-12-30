use acloud::pages::Answer;
use acloud::prelude::*;

use crate::connected;
use crate::forwarding;
use crate::hooks::boxes;
use crate::inherited;
use crate::labels;
use crate::listing::Sight;
use crate::mailbox::{self, Absence, Folders};
use crate::outbox;
use crate::people::Me;
use crate::prefs::Prefs;
use crate::signing;
use crate::snippets;
use crate::store;
use crate::views::{Frame, InheritedRow, MailboxRow};
use crate::wishes;

fn is_away(absence: &Absence) -> bool {
    let now = Timestamp::now();
    absence.enabled
        && absence.start.is_none_or(|start| start <= now)
        && absence.end.is_none_or(|end| end > now)
}

fn mailboxes() -> Result<Vec<MailboxRow>> {
    let person = acloud::me()?.id;
    let open = connected::open(&person)?;
    let left = inherited::all(&person)?;
    if open.is_empty() && left.is_empty() {
        return Ok(Vec::new());
    }
    let own = MailboxRow {
        id: None,
        address: String::new(),
        name: String::new(),
        trouble: String::new(),
        copied: true,
        unread: store::waiting(&person)?,
    };
    let others = open.into_iter().map(|row| {
        Ok(MailboxRow {
            unread: store::waiting(&connected::owner(row.id))?,
            id: Some(row.id.to_string()),
            address: row.address,
            name: row.name,
            trouble: row.trouble,
            copied: row.copied,
        })
    });
    let left = left.into_iter().map(|row| {
        Ok(MailboxRow {
            unread: store::waiting(&row.owner)?,
            id: Some(inherited::key(row.id)),
            address: row.address,
            name: String::new(),
            trouble: String::new(),
            copied: true,
        })
    });
    let all = [Ok(own)].into_iter().chain(others);
    all.chain(left).collect()
}

pub fn watched(answer: Answer, me: &Me, props: &[&str]) -> Result<Answer> {
    let person = acloud::me()?.id;
    let mut others = connected::owners(&person)?;
    others.extend(inherited::owners(&person)?);
    others.push(person);
    others.retain(|one| *one != me.id);
    let answer = answer.watch(boxes(&me.id), props);
    let more = others.iter();
    Ok(more.fold(answer, |answer, one| answer.watch(boxes(one), &["frame"])))
}

pub fn load(
    me: &Me,
    folders: &Folders,
    sight: &Sight<'_>,
    prefs: Prefs,
    keywords: &[String],
) -> Result<Frame> {
    Ok(Frame {
        person: connected::name(&me.id)?,
        folders: folders.0.clone(),
        labels: labels::among(&me.id, keywords)?,
        identities: me.identities.clone(),
        signatures: snippets::signatures(&connected::person_of(&me.id)?)?,
        prefs,
        scheduled: i64::try_from(sight.outbox.scheduled()).unwrap_or(0),
        snoozed: i64::try_from(sight.snoozed.len()).unwrap_or(0),
        away: is_away(&mailbox::absence()?),
        forwards: forwarding::confirmed(&me.id)?,
        troubles: outbox::settle(&me.id, &sight.outbox)?,
        stuck: wishes::stuck(&me.id)?,
        on_the_way: wishes::on_the_way(&me.id)?,
        mailboxes: mailboxes()?,
        may_connect: connected::is_allowed()?,
        unsigned: signing::unsigned()?,
    })
}

pub fn inherited(person: &str) -> Result<Vec<InheritedRow>> {
    let rows = inherited::all(person)?.into_iter().map(|row| InheritedRow {
        id: row.id,
        key: inherited::key(row.id),
        address: row.address,
    });
    Ok(rows.collect())
}
