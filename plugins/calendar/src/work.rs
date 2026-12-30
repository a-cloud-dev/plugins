#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    #[job]
    pub fn find(calendar: String) -> Result<()> {
        calendar
            .parse()
            .map_or(Ok(()), |id: i64| crate::find::index(id.into()))
    }

    #[job]
    pub fn settle(calendar: String) -> Result<()> {
        calendar
            .parse()
            .map_or(Ok(()), |id: i64| crate::orphaned::settle(id.into()))
    }

    #[job]
    pub fn drop_export(file: String) -> Result<()> {
        acloud::blobs::release(&file)
    }

    #[job(every = "1m")]
    pub fn ring() -> Result<()> {
        crate::upkeep::ring()
    }

    #[job(every = "1m")]
    pub fn read_again() -> Result<()> {
        crate::store::read_again()
    }

    #[job(every = "5m")]
    pub fn look_at_feeds() -> Result<()> {
        crate::feeds::look()
    }

    #[job]
    pub fn read_feed(calendar: String) -> Result<()> {
        crate::feeds::read_later(&calendar)
    }

    #[job]
    pub fn take_feed(calendar: String) -> Result<()> {
        crate::feeds::take_on(&calendar)
    }

    #[job(daily = "03:10")]
    pub fn tidy() -> Result<()> {
        crate::store::forget_old_changes()?;
        crate::transfer::forget_old()?;
        crate::store::drop_old_trash()?;
        crate::store::drop_unused_files()
    }
}
