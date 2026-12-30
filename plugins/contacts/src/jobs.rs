#[acloud::jobs]
pub mod work {
    use acloud::prelude::*;

    #[acloud::data]
    pub struct Cards {
        pub ids: Vec<Id>,
    }

    #[acloud::data]
    pub struct BookFrom {
        pub book: Id,
        pub after: i64,
    }

    #[job]
    fn index_book(from: BookFrom) -> Result<()> {
        crate::finding::proceed(&from)
    }

    #[job]
    fn index_cards(cards: Cards) -> Result<()> {
        crate::finding::refresh(&cards.ids)
    }

    #[job(every = "10m")]
    fn renew() -> Result<()> {
        crate::renew::proceed()
    }

    #[job(daily = "03:10")]
    fn tidy() -> Result<()> {
        crate::journal::purge()?;
        crate::shelf::forget_old()?;
        crate::reached::forget_old()?;
        crate::exchange::import::forget_old()?;
        crate::exchange::export::forget_old()?;
        RELEASE_PHOTOS.enqueue(&())
    }

    #[job]
    fn release_photos() -> Result<()> {
        crate::photos::release_unused()
    }
}
