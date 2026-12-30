#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    #[job(daily = "07:00")]
    pub fn tell_daily() -> Result<()> {
        crate::telling::daily()
    }

    #[job]
    pub fn drop_export(file: String) -> Result<()> {
        acloud::blobs::release(&file)
    }
}
