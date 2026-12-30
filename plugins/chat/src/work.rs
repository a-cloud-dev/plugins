pub use jobs::{ALARM, CLEAR, CLEAR_OUT, FIND, PART, REMIND, RING, STAGE, UNANSWERED};

#[acloud::jobs]
mod jobs {
    use acloud::notifications::Notification;
    use acloud::prelude::*;

    use crate::alarm::Again;
    use crate::calls::{Order, Unanswered};
    use crate::messenger::{Parted, Rung};
    use crate::shelf::Due;
    use crate::tables::Saved;
    use crate::writing::Hidden;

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

    #[job]
    fn ring(rung: Rung) -> Result<()> {
        crate::messenger::ring(&rung.event)
    }

    #[job]
    fn clear_out(room: String) -> Result<()> {
        crate::messenger::clear_out(&room)
    }

    #[job]
    fn part(parted: Parted) -> Result<()> {
        crate::messenger::part(&parted)
    }

    #[job]
    fn find(room: String) -> Result<()> {
        crate::messenger::take_in(&room)
    }

    #[job]
    fn alarm(again: Again) -> Result<()> {
        crate::alarm::again(again.alarm)
    }

    #[job]
    fn unanswered(wanted: Unanswered) -> Result<()> {
        crate::calls::unanswered(&wanted)
    }

    #[job]
    fn clear(hidden: Hidden) -> Result<()> {
        crate::writing::clear(&hidden)
    }

    #[job]
    fn stage(order: Order) -> Result<()> {
        crate::calls::carry_out(&order)
    }

    #[job(daily = "03:00")]
    fn clean() -> Result<()> {
        crate::notices::forget_old()?;
        crate::stations::tidy()?;
        crate::messenger::tidy_owed()?;
        crate::programs::tidy()
    }
}
