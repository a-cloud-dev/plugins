#[acloud::jobs]
pub mod work {
    use acloud::prelude::*;

    #[job(daily = "03:10")]
    fn tidy() -> Result<()> {
        crate::mirror::purge()?;
        crate::exchange::import::forget_old()?;
        acloud::db::save()?;
        crate::photos::release_unused()
    }
}
