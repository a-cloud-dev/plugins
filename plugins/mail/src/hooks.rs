use acloud::prelude::*;

pub fn boxes(person: &str) -> Subject {
    Subject::new("box", person)
}

pub fn clear(person: String) -> Result<()> {
    crate::prefs::forget(&person)?;
    crate::shown::forget(&person)?;
    crate::jobs::work::CLEAR.enqueue(&crate::jobs::Gone { person })
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        let mut owners = crate::connected::forget(&person)?;
        owners.push(person);
        owners.into_iter().try_for_each(super::clear)
    }
}

#[acloud::shell]
mod frame {
    use acloud::prelude::*;

    use crate::{connected, store};

    #[badge]
    fn unread() -> Result<u32> {
        let person = me()?.id;
        let others = connected::owners(&person)?;
        others
            .iter()
            .try_fold(store::waiting(&person)?, |sum, owner| {
                Ok(sum.saturating_add(store::waiting(owner)?))
            })
    }
}
