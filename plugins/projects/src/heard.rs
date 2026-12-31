#[acloud::events]
mod listeners {
    use acloud::events::platform;
    use acloud::farewell::Farewell;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        crate::leaving::settle(&gone)?;
        crate::forget::person(gone.person())
    }
}
