use acloud::http::Response;

use super::Call;
use super::boxes::{self, Kind};
use super::multistatus::{Multistatus, Plan};
use super::props::Known;
use super::refusal::{Answer, Refusal};
use super::rows::{CalendarRow, EventRow, HomeRow};
use crate::store::{self, Access, Role};

const DEFAULTS: [Known; 12] = [
    Known::ResourceType,
    Known::DisplayName,
    Known::GetCtag,
    Known::SyncToken,
    Known::SupportedReportSet,
    Known::CurrentUserPrivilegeSet,
    Known::Owner,
    Known::SupportedComponents,
    Known::ETag,
    Known::ContentLength,
    Known::ContentType,
    Known::LastModified,
];

pub fn handle(call: &Call) -> Answer<Response> {
    let is_deep = match call.header("depth").map(str::trim) {
        Some("0") => false,
        Some("1") => true,
        _ => return Err(Refusal::endless_depth()),
    };
    let plan = Plan::propfind(call, call.question()?.as_ref(), &DEFAULTS)?;
    match call.place().as_slice() {
        [] => home(call, &plan, is_deep),
        [name] if let Some(kind) = Kind::of(name) => boxes::list(call, &plan, kind, is_deep),
        [name, letter] if let Some(kind) = Kind::of(name) => {
            boxes::single(call, &plan, kind, letter)
        }
        [calendar] => collection(call, &plan, calendar, is_deep),
        [calendar, event] => single(call, &plan, calendar, event),
        _ => Err(Refusal::not_found()),
    }
}

pub fn open(name: &str) -> Answer<Access> {
    let access = store::open(name)?;
    if access.role.sees_details() {
        return Ok(access);
    }
    Err(Refusal::not_found())
}

fn owner_names(shared: &[&Access]) -> Answer<Vec<String>> {
    let ids: Vec<String> = shared
        .iter()
        .map(|one| one.calendar.owner.clone())
        .collect();
    let people = if ids.is_empty() {
        Vec::new()
    } else {
        acloud::people(&ids)?
    };
    let name = |id: &String| people.iter().find(|person| person.id == *id);
    Ok(ids
        .iter()
        .map(|id| name(id).map_or_else(String::new, |person| person.name.clone()))
        .collect())
}

fn push(call: &Call, multistatus: &mut Multistatus<'_>, calendars: &[Access]) -> Answer<()> {
    let every: Vec<&Access> = calendars.iter().collect();
    let names = owner_names(&every)?;
    for (access, owner_name) in calendars.iter().zip(&names) {
        multistatus.push(&CalendarRow {
            access,
            base: &call.base,
            account: &call.account,
            owner_name,
        });
    }
    Ok(())
}

fn home(call: &Call, plan: &Plan, is_deep: bool) -> Answer<Response> {
    let mut multistatus = Multistatus::new(plan);
    multistatus.push(&HomeRow {
        base: &call.base,
        account: &call.account,
    });
    store::begin()?;
    let own = store::own()?;
    if is_deep {
        let own = own.into_iter().map(|calendar| Access {
            calendar,
            role: Role::Owner,
            owner_account: None,
        });
        let shared = store::shared()?;
        let seen = shared.into_iter().filter(|one| one.role.sees_details());
        push(call, &mut multistatus, &own.chain(seen).collect::<Vec<_>>())?;
        boxes::push_both(call, &mut multistatus);
    }
    multistatus.finish()
}

fn collection(call: &Call, plan: &Plan, name: &str, is_deep: bool) -> Answer<Response> {
    let access = open(name)?;
    let mut multistatus = Multistatus::new(plan);
    push(call, &mut multistatus, std::slice::from_ref(&access))?;
    if is_deep {
        let prefix = call.prefix(name);
        for head in &store::all(&access)? {
            multistatus.push(&EventRow {
                prefix: &prefix,
                head,
                data: None,
            });
        }
    }
    multistatus.finish()
}

fn single(call: &Call, plan: &Plan, calendar: &str, event: &str) -> Answer<Response> {
    let object = store::one(&open(calendar)?, event)?;
    let mut multistatus = Multistatus::new(plan);
    multistatus.push(&EventRow {
        prefix: &call.prefix(calendar),
        head: &object.head,
        data: Some(&object.data),
    });
    multistatus.finish()
}
