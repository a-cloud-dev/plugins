use acloud::prelude::*;

#[data]
pub struct Waking {
    pub person: String,
    pub talk: String,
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
pub struct Passing {
    pub person: String,
    pub letter: i64,
    pub to: String,
    pub german: bool,
}

#[data]
pub struct Carrying {
    pub import: i64,
}

#[data]
pub struct Delving {
    pub person: String,
    pub letter: String,
}

#[data]
pub struct Learning {}

#[data]
pub struct Mending {}

#[data]
pub struct Stripping {
    pub person: String,
    pub keyword: String,
}

#[data]
pub struct Gone {
    pub person: String,
}

#[acloud::jobs]
pub mod work {
    use acloud::db::statement;
    use acloud::prelude::*;

    use super::{
        Carrying, Delving, Gone, Learning, Leaving, Mending, Passing, Reply, Stripping, Waking,
    };
    use crate::deeds::Rest;
    use crate::office;
    use crate::store;

    #[job]
    fn wake(waking: Waking) -> Result<()> {
        crate::snooze::end_by_job(&waking)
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
    fn forward(passing: Passing) -> Result<()> {
        office::forward(&passing)
    }

    #[job]
    fn carry(carrying: Carrying) -> Result<()> {
        crate::import::carry(&carrying)
    }

    #[job]
    fn delve(delving: Delving) -> Result<()> {
        crate::index::delve(&delving)
    }

    #[job]
    fn clear(gone: Gone) -> Result<()> {
        let letters = store::clear(&gone.person)?;
        if letters.is_empty() {
            return office::errands::forget(&gone.person);
        }
        let letters: Vec<String> = letters.iter().map(i64::to_string).collect();
        crate::index::forget(&letters)?;
        CLEAR.enqueue(&gone)
    }

    #[job]
    fn follow(rest: Rest) -> Result<()> {
        crate::deeds::go_on(rest)
    }

    #[job]
    fn expire(_: Learning) -> Result<()> {
        crate::bin::empty(Timestamp::now())
    }

    #[job]
    fn strip(stripping: Stripping) -> Result<()> {
        crate::labels::go_on(&stripping)
    }

    #[job]
    fn mend(_: Mending) -> Result<()> {
        crate::leftovers::mend()
    }

    #[job]
    fn learn(_: Learning) -> Result<()> {
        match store::learn_ways()? {
            true => LEARN.enqueue(&Learning {}),
            false => Ok(()),
        }
    }

    #[job(every = "1h")]
    fn sweep() -> Result<()> {
        office::resume()?;
        store::sweep()?;
        LEARN.enqueue(&Learning {})?;
        crate::leftovers::look()?;
        crate::bin::empty(Timestamp::now())?;
        crate::import::sweep()?;
        crate::connected::sweep()?;
        crate::posting::sweep()?;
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
        statement("DELETE FROM posted WHERE day < $1")
            .bind(Timestamp::now().unix_seconds() / 86_400 - 1)
            .execute()?;
        Ok(())
    }
}
