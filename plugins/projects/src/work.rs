use crate::{reminders, rules};

#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    use crate::rules::alone::Happened;
    use crate::rules::web::Sending;
    use crate::rules::{RuleRun, RunNow};
    use crate::search::subscriptions::Sending as FilterSending;
    use crate::transfer::run::{self, ImportFile, ImportStep};

    #[job]
    pub fn run_rules(run: RuleRun) -> Result<()> {
        super::rules::apply(&run)
    }

    #[job]
    pub fn run_once(happened: Happened) -> Result<()> {
        super::rules::alone::hear(&happened)
    }

    #[job]
    pub fn send_web(sending: Sending) -> Result<()> {
        super::rules::web::send(&sending)
    }

    #[job]
    pub fn run_now(wanted: RunNow) -> Result<()> {
        super::rules::finish(&wanted)
    }

    #[job(daily = "06:00")]
    pub fn run_daily_rules() -> Result<()> {
        super::rules::daily()
    }

    #[job(every = "1h")]
    pub fn run_hourly_rules() -> Result<()> {
        super::rules::hourly()
    }

    #[job]
    pub fn drop_export(file: String) -> Result<()> {
        acloud::blobs::release(&file)
    }

    #[job]
    pub fn carry_import(step: ImportStep) -> Result<()> {
        run::carry(&step)
    }

    #[job]
    pub fn drop_import(gone: ImportFile) -> Result<()> {
        run::drop(&gone)
    }

    #[job]
    pub fn send_filter(sending: FilterSending) -> Result<()> {
        crate::search::subscriptions::send(&sending)
    }

    #[job(every = "1h")]
    pub fn send_filters() -> Result<()> {
        crate::search::subscriptions::send_all()
    }

    #[job(every = "1h")]
    pub fn remind_due() -> Result<()> {
        super::reminders::send_due()
    }
}
