mod attached;
mod calendars;
mod changes;
mod days;
mod events;
mod facts;
mod fault;
mod fed;
mod found;
mod letters;
mod listed;
mod many;
mod mask;
mod orphans;
mod reach;
mod ringing;
mod roles;
mod searching;
mod shares;
mod spans;
mod tables;
mod tasks;
mod transfer;
mod trash;
mod upkeep;
mod watched;
mod who;
mod write;

pub use attached::{attached, drop_unused_files};
pub use calendars::{
    Access, Patch, begin, by_id, create, delete, is_untouched, open, open_to_me, own, shared,
    update,
};
pub use changes::since;
pub use days::{Tally, tally};
pub use events::{
    Head, Object, all, count, following, in_range, in_ranges, named, of_uids, one, series_in_range,
    texts, texts_of, to_change, visible,
};
pub use facts::{Facts, read as facts};
pub use fault::{Fault, Outcome};
pub use fed::{
    Fed, drop_others, due_feeds, fed_at, fed_failed, fed_read, feed, feed_of, feeds, follow,
    my_feed,
};
pub use found::{read_again, worded};
pub use letters::{Received, drop_letter, leave_letter, letter, letter_text, letters};
pub use listed::{list, offers};
pub use many::take_in;
pub use orphans::{appointed, is_orphan, orphan, taken, was_appointed, without};
pub use reach::{Held, first, free_name, held, unused};
pub use roles::{Role, Sight};
pub use searching::{Page, Stored, cursor, forget_search, keep_cursor, page, searched_after};
pub use shares::{Share, grant, leave, revoke, shares};
pub use spans::between;
pub use tables::{Calendar, CalendarDetails, CalendarOwn};
pub use tasks::{tasks, tasks_of};
pub use transfer::{Transfer, transfer};
pub use trash::{drop_old_trash, drop_thrown, one_thrown, thrown, thrown_of};
pub use upkeep::{drop_calendar, due, forget_old_changes, forget_person, give_calendar, owned_by};
pub use watched::{News, Watched, watch, watched, watched_by, watchers};
pub use who::{accounts, my_account};
pub use write::{Condition, Kept, is_over, put, remove, uid_of, whole};

pub const LARGEST_EVENT: usize = 1024 * 1024;
const MOST_CALENDARS: i64 = 100;
const MOST_EVENTS: i64 = 50_000;
const DEFAULT: &str = "personal";
const MARKER: &str = "_shared_by_";

pub fn shared_name(name: &str, account: &str) -> String {
    format!("{name}{MARKER}{account}")
}

pub fn is_shared_name(name: &str) -> bool {
    name.contains(MARKER)
}

fn split_shared(name: &str) -> Option<(&str, &str)> {
    name.rsplit_once(MARKER)
        .filter(|(name, account)| !name.is_empty() && !account.is_empty())
}

fn check_name(name: &str) -> Outcome<()> {
    let is_bad = name.is_empty()
        || name.len() > 255
        || matches!(name, "." | "..")
        || name.contains(['/', '\\'])
        || is_shared_name(name)
        || name.chars().any(char::is_control);
    if is_bad {
        let reason = "a name has 1 to 255 characters without slashes";
        return Err(Fault::Invalid(reason.to_owned()));
    }
    Ok(())
}

fn open_and_queue(calendar: &Calendar) -> acloud::Result<()> {
    if searching::open_for_search(calendar)? {
        crate::find::queue(calendar.id)?;
    }
    Ok(())
}

pub fn open_all_for_search() -> acloud::Result<()> {
    for calendar in calendars::own()? {
        acloud::db::attempt(|| open_and_queue(&calendar)).unwrap_or_else(|why| {
            acloud::log::warn!("{} is not in the search: {}", calendar.id, why.message())
        });
    }
    let managed = calendars::shared()?.into_iter();
    for access in managed.filter(|access| access.role.can_manage()) {
        if is_orphan(access.calendar.id)? {
            crate::orphaned::queue(access.calendar.id)?;
        }
    }
    Ok(())
}

pub fn tell(calendar: &Calendar) -> Outcome<()> {
    crate::around::changed(&calendar.id.to_string()).map_err(Fault::from)
}

fn now() -> i64 {
    acloud::Timestamp::now().unix_seconds()
}
