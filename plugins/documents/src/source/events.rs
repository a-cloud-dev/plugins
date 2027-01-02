#[acloud::events]
mod heard {
    use acloud::events::{Delivery, platform};
    use acloud::files::Node;
    use acloud::prelude::*;

    use super::super::{heard as source, reach};

    #[on(platform::FILE_CHANGED)]
    fn changed(node: Node) -> Result<()> {
        source::changed(&node)
    }

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        source::removed(&node)
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn withdrawn(node: Node) -> Result<()> {
        source::removed(&node)
    }

    #[on(platform::READS_CHANGED)]
    fn reads_changed(delivery: Delivery) -> Result<()> {
        reach::changed(&delivery.subject.id)
    }

    #[on(platform::READING_ENDED)]
    fn reading_ended(delivery: Delivery) -> Result<()> {
        reach::ended(&delivery.subject.id)
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        source::person_gone(&person)
    }
}
