#[acloud::jobs]
pub mod work {
    use acloud::prelude::*;

    #[job(every = "1h")]
    fn planned() -> Result<()> {
        crate::offered::sweep()?;
        crate::planned::due()
    }

    #[job]
    fn begin(due: crate::planned::Due) -> Result<()> {
        crate::planned::begin_some(&due)
    }

    #[job]
    fn find(from: crate::find::Walk) -> Result<()> {
        crate::find::walk(&from)
    }

    #[job(daily = "03:20")]
    fn tidy() -> Result<()> {
        crate::import::sweep()
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::Farewell;
    use acloud::prelude::*;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        crate::leaving::farewell(&gone)
    }
}

#[acloud::search_source]
fn findable(after: Option<String>, limit: u32) -> acloud::Result<acloud::search::Batch> {
    crate::find::everything(after, limit)
}
