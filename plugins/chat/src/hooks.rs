#[acloud::shell]
mod today {
    use acloud::prelude::*;

    #[badge]
    fn waiting() -> Result<u32> {
        crate::frame::waiting()
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::CHAT_CHANGED)]
    fn chat_changed(person: String) -> Result<()> {
        crate::live::inbox_changed(&person)
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        crate::people::forget(&person)
    }
}
