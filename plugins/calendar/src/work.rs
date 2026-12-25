#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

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

    #[job(daily = "03:10")]
    pub fn tidy() -> Result<()> {
        crate::store::forget_old_changes()?;
        crate::store::drop_old_trash()
    }
}
