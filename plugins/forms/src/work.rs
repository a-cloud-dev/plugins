#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    #[job(daily = "07:00")]
    pub fn tell_daily() -> Result<()> {
        crate::telling::daily()
    }

    #[job(daily = "03:40")]
    pub fn tidy_pictures() -> Result<()> {
        crate::pictures::tidy()
    }

    #[job]
    pub fn drop_export(file: String) -> Result<()> {
        acloud::blobs::release(&file)
    }
}
