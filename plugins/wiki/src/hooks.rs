#[acloud::shell]
mod today {
    use acloud::prelude::*;
    use acloud::shell::AgendaEntry;

    #[agenda]
    fn recent(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
        crate::home::agenda(start, end, limit)
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        crate::transfer::forget_person(&person)?;
        crate::social::forget_person(&person)
    }
}

#[acloud::search_source]
fn findable(after: Option<String>, limit: u32) -> acloud::Result<acloud::search::Batch> {
    crate::index::everything(after, limit)
}
