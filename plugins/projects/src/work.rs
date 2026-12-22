use crate::{reminders, rules};

#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    use crate::rules::RuleRun;

    #[job]
    pub fn run_rules(run: RuleRun) -> Result<()> {
        super::rules::apply(&run)
    }

    #[job(daily = "07:00")]
    pub fn remind_due() -> Result<()> {
        super::reminders::send_due()
    }
}
