use std::num::NonZeroU32;

use io_imap::rfc3501::capability::ImapCapabilityGet;
use io_imap::rfc3501::copy::{ImapCopyUid, ImapMessageCopy, ImapMessageCopyOptions};
use io_imap::rfc3501::create::ImapMailboxCreate;
use io_imap::rfc3501::expunge::ImapMailboxExpunge;
use io_imap::rfc3501::search::{ImapMessageSearch, ImapMessageSearchOptions};
use io_imap::rfc3501::select::{ImapMailboxSelect, ImapMailboxSelectOptions};
use io_imap::rfc3501::store::{ImapMessageStoreOptions, ImapMessageStoreSilent};
use io_imap::rfc4315::expunge_uid::ImapMessageExpungeUid;
use io_imap::rfc6851::r#move::{ImapMessageMove, ImapMessageMoveOptions};
use io_imap::types::core::Vec1;
use io_imap::types::flag::{Flag, StoreType};
use io_imap::types::mailbox::Mailbox;
use io_imap::types::search::SearchKey;
use io_imap::types::sequence::SequenceSet;

use super::{Broken, Reader};
use crate::wire::Way;
use crate::wishes::{Done, Sign};

type Landed = Option<(u32, u32)>;

#[derive(Clone, Copy)]
pub struct Able {
    can_move: bool,
    can_expunge_one: bool,
}

fn mailbox(name: &str) -> Result<Mailbox<'static>, Broken> {
    Mailbox::try_from(name.to_owned()).map_err(|_| Broken::Odd)
}

fn only(uid: NonZeroU32) -> Result<SequenceSet, Broken> {
    let text = uid.to_string();
    text.as_str().try_into().map_err(|_| Broken::Odd)
}

fn landed(uid: NonZeroU32, copied: Option<ImapCopyUid>) -> Landed {
    let copied = copied?;
    let [source] = copied.source.as_slice() else {
        return None;
    };
    let [there] = copied.destination.as_slice() else {
        return None;
    };
    let is_one = *source == (uid..=uid) && there.start() == there.end();
    (is_one && copied.uid_validity > 0).then(|| (copied.uid_validity, there.start().get()))
}

impl<W: Way> Reader<W> {
    pub async fn able(&mut self) -> Result<Able, Broken> {
        let said = self.run(ImapCapabilityGet::new()).await?;
        let has = |word: &str| {
            let mut said = said.iter();
            said.any(|one| one.to_string().eq_ignore_ascii_case(word))
        };
        Ok(Able {
            can_move: has("MOVE"),
            can_expunge_one: has("UIDPLUS"),
        })
    }

    pub async fn select(&mut self, folder: &str) -> Result<u32, Broken> {
        let select = ImapMailboxSelect::new(mailbox(folder)?, ImapMailboxSelectOptions::default());
        let found = self.run(select).await?.data;
        Ok(found.uid_validity.ok_or(Broken::Odd)?.get())
    }

    pub async fn create(&mut self, folder: &str) -> Result<(), Broken> {
        self.run(ImapMailboxCreate::new(mailbox(folder)?)).await
    }

    async fn store(
        &mut self,
        uid: NonZeroU32,
        flag: Flag<'static>,
        is: bool,
    ) -> Result<(), Broken> {
        let kind = if is {
            StoreType::Add
        } else {
            StoreType::Remove
        };
        let options = ImapMessageStoreOptions { uid: true };
        let store = ImapMessageStoreSilent::new(only(uid)?, kind, vec![flag], options);
        self.run(store).await
    }

    pub async fn mark(&mut self, uid: NonZeroU32, sign: Sign, is: bool) -> Result<(), Broken> {
        let flag = match sign {
            Sign::Seen => Flag::Seen,
            Sign::Flagged => Flag::Flagged,
        };
        self.store(uid, flag, is).await
    }

    async fn make_sure_of(&mut self, able: Able, uid: NonZeroU32) -> Result<(), Broken> {
        if able.can_expunge_one {
            return Ok(());
        }
        let options = ImapMessageSearchOptions { uid: true };
        let search = ImapMessageSearch::new(Vec1::from(SearchKey::Deleted), options);
        let others = self.run(search).await?.data;
        match others.iter().any(|one| *one != uid) {
            true => Err(Broken::Refused("other mails would go too".to_owned())),
            false => Ok(()),
        }
    }

    pub async fn spare(&mut self, uid: NonZeroU32) -> Result<(), Broken> {
        self.store(uid, Flag::Deleted, false).await
    }

    pub async fn erase(&mut self, able: Able, uid: NonZeroU32) -> Result<(), Broken> {
        self.make_sure_of(able, uid).await?;
        self.store(uid, Flag::Deleted, true).await?;
        let gone = match able.can_expunge_one {
            true => self
                .run(ImapMessageExpungeUid::new(only(uid)?))
                .await
                .map(|_| ()),
            false => self.run(ImapMailboxExpunge::new()).await.map(|_| ()),
        };
        if matches!(gone, Err(Broken::Refused(_))) {
            self.spare(uid).await?;
        }
        gone
    }

    pub async fn bring_to(
        &mut self,
        able: Able,
        uid: NonZeroU32,
        folder: &str,
    ) -> Result<Done, Broken> {
        let target = mailbox(folder)?;
        if able.can_move {
            let options = ImapMessageMoveOptions { uid: true };
            let moved = ImapMessageMove::new(only(uid)?, target, options);
            return Ok(Done::Moved(landed(uid, self.run(moved).await?)));
        }
        self.make_sure_of(able, uid).await?;
        let options = ImapMessageCopyOptions { uid: true };
        let copied = ImapMessageCopy::new(only(uid)?, target, options);
        Ok(Done::Copied(landed(uid, self.run(copied).await?)))
    }
}
