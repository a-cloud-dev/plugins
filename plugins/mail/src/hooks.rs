use acloud::prelude::*;

pub fn boxes(person: &str) -> Subject {
    Subject::new("box", person)
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        crate::prefs::forget(&person)?;
        crate::shown::forget(&person)?;
        crate::jobs::work::CLEAR.enqueue(&crate::jobs::Gone { person })
    }
}

#[acloud::shell]
mod frame {
    use acloud::prelude::*;

    use crate::{mailbox, store};

    #[badge]
    fn unread() -> Result<u32> {
        store::waiting(&mailbox::person()?)
    }
}
