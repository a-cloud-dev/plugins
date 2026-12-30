#[acloud::shell]
mod today {
    use acloud::prelude::*;

    #[badge]
    fn waiting() -> Result<u32> {
        crate::frame::waiting()
    }
}

#[acloud::search_source]
fn everything(after: Option<String>, _limit: u32) -> acloud::Result<acloud::search::Batch> {
    crate::messenger::everything(after.as_deref())
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::Farewell;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::calendar;

    #[on(calendar::DATES_CHANGED)]
    fn dates_changed(calendar: String) -> Result<()> {
        crate::live::dates_changed(&calendar)
    }

    #[on(platform::FILE_CHANGED)]
    fn file_changed(node: Node) -> Result<()> {
        crate::linked::changed(node.id())
    }

    #[on(platform::FILE_REMOVED)]
    fn file_removed(node: Node) -> Result<()> {
        crate::linked::changed(node.id())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        crate::departed::farewell(&gone)
    }
}
