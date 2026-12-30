#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    use crate::{FACES, WORK, consent, indexing, looking, parts, ruling, shutting, sources};

    #[job(daily = "03:20")]
    fn look_after() -> Result<()> {
        if !ruling::has_faces()? {
            consent::take_back_all()?;
        }
        sources::forget_long_gone()?;
        sources::walk_all_again()?;
        indexing::put_back()?;
        looking::put_back()?;
        parts::tell(WORK, "")?;
        parts::tell(FACES, "")
    }

    #[job(every = "1h")]
    fn look_for_shut() -> Result<()> {
        sources::look_again_for_missing()?;
        shutting::begin()?;
        parts::tell(WORK, "")
    }

    #[job(every = "1h")]
    fn wake_at_night() -> Result<()> {
        if ruling::night()?.is_some() {
            parts::tell(FACES, "")?;
        }
        Ok(())
    }
}
