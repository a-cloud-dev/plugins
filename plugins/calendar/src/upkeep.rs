use acloud::Timestamp;
use acloud::prelude::*;

use crate::provider::{Key, Reminder};
use crate::{schedule, store};

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::{Decided, Farewell};
    use acloud::prelude::*;
    use acloud::sharing::Grantee;

    #[on(platform::GROUP_REMOVED)]
    fn group_removed(group: String) -> Result<()> {
        crate::orphaned::gone(&Grantee::Group(group))
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        crate::departed::calendars(&gone)?;
        let person = gone.person().to_owned();
        crate::orphaned::gone(&Grantee::User(person.clone()))?;
        crate::transfer::forget(&person)?;
        crate::proof::forget(&person)?;
        crate::guests::forget(&person)?;
        crate::reached::forget(&person)?;
        crate::store::forget_person(&person)
    }

    #[on(platform::THING_HANDED_OVER)]
    fn handed_over(thing: Decided) -> Result<()> {
        crate::departed::handed_over(&thing)
    }

    #[on(platform::THING_DELETED)]
    fn deleted(thing: Decided) -> Result<()> {
        crate::departed::deleted(&thing)
    }
}

pub fn ring() -> Result<()> {
    for due in store::due()? {
        let calendar = due.calendar.to_string();
        for ring in &due.rings {
            if schedule::is_off(&due.data, &due.own, ring.start) {
                continue;
            }
            crate::around::remind(&Reminder {
                id: format!("{}-{}-{}", due.id, ring.start, ring.minutes),
                person: due.person.clone(),
                key: Key::new(&calendar, &due.uid),
                title: due.title.clone(),
                start: Timestamp::from_unix_seconds(ring.start),
            })?;
        }
    }
    Ok(())
}
