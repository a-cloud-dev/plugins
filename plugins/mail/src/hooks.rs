use acloud::prelude::*;

pub fn boxes(person: &str) -> Subject {
    Subject::new("box", person)
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::MAIL_CHANGED)]
    fn mail_changed(person: String) -> Result<()> {
        acloud::live::changed(super::boxes(&person))
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        crate::prefs::forget(&person)
    }
}

#[acloud::shell]
mod frame {
    use acloud::prelude::*;

    use crate::mailbox::{Folders, Kind};

    #[badge]
    fn unread() -> Result<u32> {
        let folders = Folders::load()?;
        let inbox = folders.0.iter().find(|one| one.kind == Kind::Inbox);
        let unread = inbox.map_or(0, |inbox| inbox.unread);
        Ok(u32::try_from(unread).unwrap_or(u32::MAX))
    }
}
