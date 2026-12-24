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
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        crate::prefs::forget(&person)?;
        crate::reached::forget(&person)?;
        crate::shelf::forget(&person)
    }
}
