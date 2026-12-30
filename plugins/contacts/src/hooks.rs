#[acloud::shell]
mod home {
    use acloud::prelude::*;
    use acloud::shell::AgendaEntry;

    #[agenda]
    fn birthdays(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
        crate::birthdays::agenda(start, end, limit)
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::{Decided, Farewell};
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        crate::departed::farewell(&gone)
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
