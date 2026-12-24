use acloud::prelude::*;

#[data]
pub struct Waking {
    pub person: String,
    pub talk: String,
}

#[data]
pub struct Arriving {
    pub person: String,
}

#[data]
pub struct Leaving {
    pub parcel: i64,
}

#[data]
pub struct Reply {
    pub person: String,
    pub to: String,
    pub subject: String,
    pub parent: Option<String>,
}

#[data]
pub struct Gone {
    pub person: String,
}

#[acloud::jobs]
pub mod work {
    use acloud::db::statement;
    use acloud::prelude::*;

    use super::{Arriving, Gone, Leaving, Reply, Waking};
    use crate::office;
    use crate::store;

    #[job]
    fn wake(waking: Waking) -> Result<()> {
        crate::snooze::end_by_job(&waking)
    }

    #[job]
    fn sort(arriving: Arriving) -> Result<()> {
        crate::sorting::arrived(&arriving.person)
    }

    #[job]
    fn leave(leaving: Leaving) -> Result<()> {
        office::leave(leaving.parcel)
    }

    #[job]
    fn reply(reply: Reply) -> Result<()> {
        office::reply(&reply)
    }

    #[job]
    fn clear(gone: Gone) -> Result<()> {
        match store::clear(&gone.person)? {
            true => CLEAR.enqueue(&gone),
            false => Ok(()),
        }
    }

    #[job(every = "1h")]
    fn sweep() -> Result<()> {
        office::resume()?;
        store::sweep()?;
        crate::shown::sweep()
    }

    #[job(daily = "03:20")]
    fn tidy() -> Result<()> {
        statement("DELETE FROM writing WHERE gone_at < now()").execute()?;
        statement("DELETE FROM outgoing WHERE send_at < now() - interval '30 days'").execute()?;
        statement(
            "DELETE FROM parcel WHERE state <> 'waiting' AND send_at < now() - interval '30 days'",
        )
        .execute()?;
        Ok(())
    }
}
