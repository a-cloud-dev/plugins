#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    #[job]
    pub fn drop_export(file: String) -> Result<()> {
        acloud::blobs::release(&file)
    }
}
