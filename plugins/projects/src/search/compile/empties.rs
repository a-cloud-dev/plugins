use super::super::ast::Field;
use super::atom::Slot;

pub fn slot_of(field: Field) -> Option<Slot> {
    Some(match field {
        Field::Assignee => "assignee",
        Field::Reporter => "reporter",
        Field::Labels => "label",
        Field::Component => "component",
        Field::FixVersion => "fixversion",
        Field::AffectedVersion => "affected",
        Field::Sprint => "sprint",
        Field::Due => "due",
        Field::Start => "start",
        Field::Resolved => "resolved",
        Field::Resolution => "resolution",
        Field::Parent => "parent",
        Field::Security => "security",
        Field::Team => "team",
        Field::Points => "points",
        Field::Estimate => "estimate",
        Field::Remaining => "remaining",
        Field::Description => "description",
        Field::Watcher => "watcher",
        Field::Flagged => "flagged",
        Field::Archived => "archived",
        _ => return None,
    })
}
