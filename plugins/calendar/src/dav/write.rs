use acloud_dav::{Answer, CALDAV, Change, Refusal, Saved, Transfer, When, names};

use super::entries::{COLOR, COMPONENTS, DESCRIPTION, TIMEZONE};
use super::tree::open;
use crate::invitations;
use crate::schedule;
use crate::store::{self, Condition, Kept, LARGEST_EVENT, Patch, is_shared_name};

fn is_box(name: &str) -> bool {
    matches!(name, "inbox" | "outbox")
}

fn condition(when: When) -> Condition {
    match when {
        When::Absent => Condition::Absent,
        When::Unchanged(tag) if !tag.contains(',') => Condition::Etag(tag),
        _ => Condition::None,
    }
}

fn saved(kept: &Kept) -> Saved {
    if kept.is_new {
        Saved::created(kept.etag.clone())
    } else {
        Saved::replaced(kept.etag.clone())
    }
}

pub fn put(path: &[&str], body: &[u8], when: When) -> Answer<Saved> {
    let [calendar, event] = path else {
        return Err(Refusal::not_allowed("Objects live inside a calendar"));
    };
    if body.len() > LARGEST_EVENT {
        return Err(Refusal::too_large(LARGEST_EVENT));
    }
    let data = std::str::from_utf8(body)
        .map_err(|_| Refusal::bad_request("The request body is not UTF-8"))?;
    if is_box(calendar) {
        let reason = "Scheduling messages are written by the server";
        return Err(Refusal::forbidden(reason));
    }
    let access = open(calendar)?;
    let done = schedule::put(&access, event, data, &condition(when))?;
    store::tell(&access.calendar)?;
    let (before, after) = (done.before.as_deref(), Some(done.after.as_str()));
    invitations::tell_ahead(&access.calendar.owner, before, after);
    Ok(saved(&done.kept))
}

pub fn delete(path: &[&str], when: When) -> Answer<()> {
    match path {
        [name] if is_box(name) => Err(Refusal::forbidden("The scheduling boxes cannot be deleted")),
        [name] if is_shared_name(name) => Ok(store::leave(&open(name)?)?),
        [name] => Ok(store::delete(&open(name)?.calendar)?),
        ["inbox", letter] => {
            let letter = store::letter(letter)?;
            Ok(store::drop_letter(&letter.name)?)
        }
        ["outbox", _] => Err(Refusal::not_found()),
        [calendar, event] => {
            let access = open(calendar)?;
            let before = schedule::remove(&access, event, &condition(when))?;
            store::tell(&access.calendar)?;
            invitations::tell_ahead(&access.calendar.owner, before.as_deref(), None);
            Ok(())
        }
        _ => Err(Refusal::not_allowed("The home cannot be deleted")),
    }
}

pub fn transfer(from: &[&str], to: &[&str], how: Transfer) -> Answer<Saved> {
    let [from, name] = from else {
        return Err(Refusal::not_allowed("Only objects can be copied or moved"));
    };
    let [to, new_name] = to else {
        let reason = "The destination must be an object in a calendar";
        return Err(Refusal::bad_request(reason));
    };
    if is_shared_name(from) || is_shared_name(to) {
        let reason = "Objects cannot be copied or moved to or from shared calendars";
        return Err(Refusal::forbidden(reason));
    }
    let (from, to) = (open(from)?.calendar, open(to)?.calendar);
    let done = schedule::transfer(&store::Transfer {
        from: &from,
        name,
        to: &to,
        new_name,
        is_move: how.is_move,
        may_replace: how.overwrite,
    })?;
    store::tell(&from)?;
    store::tell(&to)?;
    Ok(saved(&done))
}

fn apply(patch: &mut Patch, change: &Change<'_>) -> bool {
    let field = if change.is(names::DISPLAY_NAME) {
        &mut patch.title
    } else if change.is(DESCRIPTION) {
        &mut patch.description
    } else if change.is(COLOR) {
        &mut patch.color
    } else if change.is(TIMEZONE) {
        &mut patch.timezone
    } else {
        return false;
    };
    *field = Some(change.text());
    true
}

fn components(changes: &[Change<'_>]) -> Vec<String> {
    changes
        .iter()
        .filter(|change| change.is(COMPONENTS))
        .flat_map(|change| &change.element.children)
        .filter(|component| component.is(CALDAV, "comp"))
        .filter_map(|component| component.attr("name"))
        .map(str::to_uppercase)
        .collect()
}

fn declares_calendar(changes: &[Change<'_>]) -> bool {
    changes.iter().any(|change| {
        change.is(names::RESOURCE_TYPE) && change.element.child(CALDAV, "calendar").is_some()
    })
}

pub fn make(is_mkcol: bool, path: &[&str], changes: &[Change<'_>]) -> Answer<()> {
    let [name] = path else {
        let reason = "Collections live directly below the home";
        return Err(Refusal::not_allowed(reason));
    };
    if is_mkcol && !declares_calendar(changes) {
        let reason = "Only calendars can be created here";
        return Err(Refusal::forbidden(reason));
    }
    if is_box(name) {
        return Err(store::Fault::Exists.into());
    }
    let mut patch = Patch::default();
    for change in changes {
        apply(&mut patch, change);
    }
    store::create(name, patch.into_details(), components(changes))?;
    Ok(())
}

pub fn change(path: &[&str], changes: &[Change<'_>]) -> Answer<Vec<bool>> {
    let [name] = path else {
        let reason = "Only calendars have properties to change";
        return Err(Refusal::forbidden(reason));
    };
    let access = open(name)?;
    let mut patch = Patch::default();
    let made: Vec<bool> = changes.iter().map(|one| apply(&mut patch, one)).collect();
    if made.iter().all(|done| *done) {
        if !access.role.can_manage() {
            let reason = "Only the owner or a manager changes the properties of a shared calendar";
            return Err(Refusal::forbidden(reason));
        }
        store::update(&access.calendar, patch)?;
        store::tell(&access.calendar)?;
    }
    Ok(made)
}
