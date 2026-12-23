use acloud::prelude::*;

#[data]
pub struct Waking {
    pub person: String,
    pub talk: String,
}

#[acloud::jobs]
pub mod work {
    use acloud::db::statement;
    use acloud::prelude::*;

    use super::Waking;

    #[job]
    fn wake(waking: Waking) -> Result<()> {
        crate::snooze::tell(&waking)
    }

    #[job(every = "1h")]
    fn sweep() -> Result<()> {
        crate::shown::sweep()
    }

    #[job(daily = "03:20")]
    fn tidy() -> Result<()> {
        statement("DELETE FROM writing WHERE gone_at < now()").execute()?;
        statement("DELETE FROM outgoing WHERE send_at < now() - interval '30 days'").execute()?;
        Ok(())
    }
}
