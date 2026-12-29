use acloud::prelude::*;

use crate::connected;
use crate::forwarding;
use crate::labels;
use crate::listing::Sight;
use crate::mailbox::{self, Absence, Folders};
use crate::outbox;
use crate::people::Me;
use crate::prefs::Prefs;
use crate::snippets;
use crate::store;
use crate::views::{Frame, MailboxRow};

fn is_away(absence: &Absence) -> bool {
    let now = Timestamp::now();
    absence.enabled
        && absence.start.is_none_or(|start| start <= now)
        && absence.end.is_none_or(|end| end > now)
}

fn mailboxes() -> Result<Vec<MailboxRow>> {
    let open = connected::open(&acloud::me()?.id)?.into_iter();
    let rows = open.map(|row| {
        Ok(MailboxRow {
            unread: store::waiting(&connected::owner(row.id))?,
            id: row.id,
            address: row.address,
            trouble: row.trouble,
        })
    });
    rows.collect()
}

pub fn load(
    me: &Me,
    folders: &Folders,
    sight: &Sight<'_>,
    prefs: Prefs,
    keywords: &[String],
) -> Result<Frame> {
    Ok(Frame {
        person: me.id.clone(),
        folders: folders.0.clone(),
        labels: labels::among(&me.id, keywords)?,
        identities: me.identities.clone(),
        signatures: snippets::signatures(&me.id)?,
        prefs,
        scheduled: i64::try_from(sight.outbox.scheduled()).unwrap_or(0),
        snoozed: i64::try_from(sight.snoozed.len()).unwrap_or(0),
        away: is_away(&mailbox::absence()?),
        forwards: forwarding::confirmed(&me.id)?,
        troubles: outbox::settle(&sight.outbox)?,
        mailboxes: mailboxes()?,
        may_connect: connected::is_allowed()?,
    })
}
