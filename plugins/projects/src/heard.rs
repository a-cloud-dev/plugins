#[acloud::events]
mod listeners {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        crate::forget::person(&person)
    }
}
