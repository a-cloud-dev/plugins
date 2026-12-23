pub use jobs::REMIND;

#[acloud::jobs]
mod jobs {
    use acloud::notifications::Notification;
    use acloud::prelude::*;

    use crate::shelf::Due;
    use crate::tables::Saved;

    #[job]
    fn remind(due: Due) -> Result<()> {
        let Some(saved) = Saved::query().filter(Saved::ID.eq(due.saved)).first()? else {
            return Ok(());
        };
        let is_due = saved.remind_at.is_some_and(|at| at <= Timestamp::now());
        if saved.state != "open" || !is_due {
            return Ok(());
        }
        Notification::new("reminder", &saved, "/later")
            .argument("title", saved.words.clone())
            .send(std::slice::from_ref(&saved.person))?;
        crate::live::inbox_changed(&saved.person)
    }

    #[job(daily = "03:00")]
    fn clean() -> Result<()> {
        crate::notices::forget_old()?;
        crate::media::forget_old()
    }
}
