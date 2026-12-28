use std::collections::BTreeSet;

use acloud::prelude::*;

#[data]
pub struct PageWork {
    pub pages: Vec<Id>,
}

#[data]
pub struct SpaceWork {
    pub space: Id,
    pub after: i64,
}

#[data]
pub struct FileWork {
    pub files: Vec<String>,
}

#[data]
pub struct LeafWork {
    pub blob: String,
    pub from: usize,
}

#[data]
pub struct PlannedWork {
    pub page: Id,
    pub person: String,
    pub name: String,
    pub at: Timestamp,
    pub summary: String,
    pub quiet: bool,
}

#[data]
pub struct AskedWork {
    pub page: Id,
    pub person: String,
    pub name: String,
}

#[data]
pub struct CrewWork {
    pub page: Id,
    pub groups: BTreeSet<String>,
    pub told: BTreeSet<String>,
    pub from: String,
    pub name: String,
    pub words: String,
}

#[data]
pub struct DigestWork {
    pub after: Id,
}

#[data]
pub struct TransferWork {
    pub transfer: Id,
}

#[acloud::jobs]
pub mod work {
    use acloud::db::statement;
    use acloud::prelude::*;

    use super::{
        AskedWork, CrewWork, DigestWork, FileWork, LeafWork, PageWork, PlannedWork, SpaceWork,
        TransferWork,
    };
    use crate::{
        asking, comments, crews, digest, drafts, filed, index, planned, removal, transfer,
    };

    #[job]
    fn index_pages(input: PageWork) -> Result<()> {
        let at = input.pages.len().min(index::IN_ONE_JOB);
        let (now, later) = input.pages.split_at(at);
        for some in now.chunks(index::AT_ONCE) {
            index::write(some)?;
            acloud::db::save()?;
        }
        if later.is_empty() {
            return Ok(());
        }
        INDEX_PAGES.enqueue(&PageWork {
            pages: later.to_vec(),
        })
    }

    #[job]
    fn index_space(input: SpaceWork) -> Result<()> {
        let rows: Vec<(Id,)> =
            statement("SELECT id FROM wiki_page WHERE space = $1 AND id > $2 ORDER BY id LIMIT $3")
                .bind(input.space)
                .bind(input.after)
                .bind(i64::try_from(index::AT_ONCE)?)
                .rows()?;
        let pages: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
        let Some(last) = pages.last().copied() else {
            return Ok(());
        };
        index::write(&pages)?;
        INDEX_SPACE.enqueue(&SpaceWork {
            space: input.space,
            after: last.get(),
        })
    }

    #[job]
    fn publish_planned(input: PlannedWork) -> Result<()> {
        planned::run(&input)
    }

    #[job]
    fn tell_deciders(input: AskedWork) -> Result<()> {
        asking::tell_deciders(&input)
    }

    #[job]
    fn tell_crews(input: CrewWork) -> Result<()> {
        crews::tell(&input)
    }

    #[job]
    fn release_files(input: FileWork) -> Result<()> {
        input
            .files
            .iter()
            .try_for_each(|file| acloud::blobs::release(file))
    }

    #[job]
    fn read_files(input: FileWork) -> Result<()> {
        filed::read(&input.files)
    }

    #[job]
    fn read_leaves(input: LeafWork) -> Result<()> {
        filed::read_leaves(&input)
    }

    #[job(daily = "03:15")]
    fn read_missing_files() -> Result<()> {
        let mut after = 0;
        while let Some(last) = filed::read_missing(after)? {
            acloud::db::save()?;
            after = last;
        }
        Ok(())
    }

    #[job]
    fn transfer(input: TransferWork) -> Result<()> {
        transfer::step(input.transfer)
    }

    #[job]
    fn digest(input: DigestWork) -> Result<()> {
        digest::step(input.after)
    }

    #[job(daily = "05:40")]
    fn daily_digest() -> Result<()> {
        digest::step(Id::from(0))
    }

    #[job(daily = "03:50")]
    fn forget_transfers() -> Result<()> {
        transfer::forget_old()
    }

    #[job(daily = "03:10")]
    fn learn_comments() -> Result<()> {
        while comments::learn_words()? {
            acloud::db::save()?;
        }
        Ok(())
    }

    #[job(daily = "03:35")]
    fn forget_drafts() -> Result<()> {
        drafts::forget_discarded()?;
        comments::forget_deleted()?;
        asking::forget_old()
    }

    #[job(daily = "03:20")]
    fn empty_trash() -> Result<()> {
        loop {
            let pages = removal::expired()?;
            if pages.is_empty() {
                return crate::discards::forget_old();
            }
            removal::erase(&pages)?;
            acloud::db::save()?;
        }
    }
}
