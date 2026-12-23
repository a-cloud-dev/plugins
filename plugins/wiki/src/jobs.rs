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

#[acloud::jobs]
pub mod work {
    use acloud::db::statement;
    use acloud::prelude::*;

    use super::{FileWork, PageWork, SpaceWork};
    use crate::{index, removal};

    #[job]
    fn index_pages(input: PageWork) -> Result<()> {
        let at = input.pages.len().min(index::IN_ONE_JOB);
        let (now, later) = input.pages.split_at(at);
        now.chunks(index::AT_ONCE).try_for_each(index::write)?;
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
    fn release_files(input: FileWork) -> Result<()> {
        input
            .files
            .iter()
            .try_for_each(|file| acloud::blobs::release(file))
    }

    #[job(daily = "03:20")]
    fn empty_trash() -> Result<()> {
        loop {
            let pages = removal::expired()?;
            if pages.is_empty() {
                return Ok(());
            }
            removal::erase(&pages)?;
            acloud::db::save()?;
        }
    }
}
