use acloud::ErrorKind;
use acloud::db;
use acloud::prelude::*;
use acloud::sharing;

use super::fault::{Fault, Outcome};
use super::roles::{Role, Sight};
use super::searching::{close_for_search, open_for_search};
use super::tables::{Calendar, NewCalendar};
use super::{DEFAULT, MOST_CALENDARS, check_name, listed, split_shared, who};
use crate::words::Words;

const COMPONENTS: [&str; 3] = ["VEVENT", "VTODO", "VJOURNAL"];
const KIND: &str = "calendar";
const LONGEST_TEXT: usize = 4096;

pub struct Access {
    pub calendar: Calendar,
    pub role: Role,
    pub owner_account: Option<String>,
}

#[derive(Default)]
pub struct Details {
    pub title: String,
    pub description: String,
    pub color: String,
    pub timezone: String,
}

#[derive(Default)]
pub struct Patch {
    pub title: Option<String>,
    pub description: Option<String>,
    pub color: Option<String>,
    pub timezone: Option<String>,
}

impl Patch {
    pub fn into_details(self) -> Details {
        Details {
            title: self.title.unwrap_or_default(),
            description: self.description.unwrap_or_default(),
            color: self.color.unwrap_or_default(),
            timezone: self.timezone.unwrap_or_default(),
        }
    }
}

impl Calendar {
    pub fn is_default(&self) -> bool {
        self.name == DEFAULT
    }
}

impl Calendar {
    pub fn takes(&self, kind: &str) -> bool {
        let held = &self.components.0;
        kind != "VEVENT" || held.is_empty() || held.iter().any(|one| one == kind)
    }
}

impl Access {
    pub fn own(calendar: Calendar) -> Self {
        Self {
            calendar,
            role: Role::Owner,
            owner_account: None,
        }
    }

    pub fn can_write(&self) -> bool {
        self.role.can_write() && !self.calendar.fed
    }

    pub fn require_write(&self) -> Outcome<()> {
        if self.can_write() {
            return Ok(());
        }
        Err(Fault::Denied("This calendar can only be read"))
    }

    pub fn require_full(&self, class: &str) -> Outcome<()> {
        match self.role.sight(class) {
            Sight::Full => Ok(()),
            Sight::Hidden => Err(Fault::NotFound),
            Sight::Masked => Err(Fault::Denied("This event is only shared as busy time")),
        }
    }
}

fn check_texts(texts: [&str; 4]) -> Outcome<()> {
    if texts.iter().any(|text| text.len() > LONGEST_TEXT) {
        return Err(Fault::Invalid("a text is too long".to_owned()));
    }
    Ok(())
}

fn add(owner: &str, name: &str, details: Details, components: Vec<String>) -> Result<Calendar> {
    let calendar = Calendar::insert(NewCalendar {
        owner: owner.to_owned(),
        name: name.to_owned(),
        title: details.title,
        description: details.description,
        color: details.color,
        timezone: details.timezone,
        components: Json(components),
        seq: 0,
        forgotten: 0,
        offered: false,
        fed: false,
    })?;
    calendar.resource().register()?;
    if me()?.id != owner {
        calendar.resource().transfer(owner)?;
    }
    open_for_search(&calendar)?;
    Ok(calendar)
}

fn every_component() -> Vec<String> {
    COMPONENTS.map(str::to_owned).to_vec()
}

fn find(owner: &str, name: &str) -> Result<Option<Calendar>> {
    Calendar::query()
        .filter(Calendar::OWNER.eq(owner.to_owned()))
        .filter(Calendar::NAME.eq(name.to_owned()))
        .first()
}

fn own_name() -> Result<String> {
    Ok(Words::of(me()?.language.as_deref()).personal.to_owned())
}

fn default(owner: &str) -> Result<Calendar> {
    let is_mine = me()?.id == owner;
    let title = if is_mine { own_name()? } else { String::new() };
    let made = db::attempt(|| {
        let details = Details {
            title: title.clone(),
            ..Details::default()
        };
        add(owner, DEFAULT, details, every_component())
    });
    match made {
        Err(error) if error.kind() == ErrorKind::Conflict => {
            find(owner, DEFAULT)?.ok_or_else(Error::not_found)
        }
        other => other,
    }
}

pub fn first_of(person: &str) -> Result<Calendar> {
    match find(person, DEFAULT)? {
        Some(calendar) => Ok(calendar),
        None => default(person),
    }
}

pub fn open_to_me(person: &str) -> Result<Vec<Access>> {
    let calendars = Calendar::query()
        .filter(Calendar::OWNER.eq(person.to_owned()))
        .order_by(Calendar::NAME)
        .order_by(Calendar::ID)
        .all()?;
    let is_me = me()?.id == person;
    let held = if is_me || calendars.is_empty() {
        Vec::new()
    } else {
        sharing::accessible(KIND, "busy")?
    };
    let is_open = |calendar: &Calendar| {
        let id = calendar.id.to_string();
        is_me || held.iter().any(|one| one.id == id)
    };
    Ok(calendars
        .into_iter()
        .filter(is_open)
        .map(Access::own)
        .collect())
}

pub fn begin() -> Result<()> {
    let calendar = first_of(&me()?.id)?;
    if !calendar.title.is_empty() {
        return Ok(());
    }
    db::statement(r#"UPDATE "calendar" SET "title" = $2 WHERE "id" = $1"#)
        .bind(calendar.id)
        .bind(own_name()?)
        .execute()
        .map(drop)
}

pub fn own() -> Result<Vec<Calendar>> {
    let me = me()?.id;
    let mut found = Calendar::query()
        .filter(Calendar::OWNER.eq(me))
        .order_by(Calendar::NAME)
        .order_by(Calendar::ID)
        .all()?;
    found.sort_by(|one, other| {
        let place = |calendar: &Calendar| (!calendar.is_default(), calendar.name.clone());
        place(one).cmp(&place(other))
    });
    Ok(found)
}

pub fn is_untouched() -> Result<bool> {
    Ok(own()?.iter().all(|calendar| calendar.seq == 0))
}

pub fn shared() -> Result<Vec<Access>> {
    let found = reachable()?;
    if !found.iter().any(|one| one.calendar.offered) {
        return Ok(found);
    }
    let listed = listed::mine()?;
    let is_mine = |one: &Access| !one.calendar.offered || listed.contains(&one.calendar.id);
    Ok(found.into_iter().filter(is_mine).collect())
}

pub(super) fn reachable() -> Result<Vec<Access>> {
    let me = me()?.id;
    let held = sharing::accessible(KIND, "busy")?;
    let ids: Vec<Id> = held.iter().filter_map(|one| one.id.parse().ok()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let calendars = Calendar::query()
        .filter(Calendar::ID.is_in(ids))
        .filter(Calendar::OWNER.ne(me))
        .order_by(Calendar::NAME)
        .order_by(Calendar::ID)
        .all()?;
    let owners: Vec<&str> = calendars.iter().map(|one| one.owner.as_str()).collect();
    let accounts = who::accounts(&owners)?;
    let found = calendars.into_iter().zip(accounts);
    Ok(found
        .filter_map(|(calendar, account)| {
            let account = account.unwrap_or_else(|| calendar.owner.clone());
            let id = calendar.id.to_string();
            let role = Role::of(&held.iter().find(|one| one.id == id)?.actions)?;
            Some(Access {
                calendar,
                role,
                owner_account: Some(account),
            })
        })
        .collect())
}

pub fn open(name: &str) -> Outcome<Access> {
    if let Some((name, account)) = split_shared(name) {
        return shared()?
            .into_iter()
            .find(|one| one.calendar.name == name && one.owner_account.as_deref() == Some(account))
            .ok_or(Fault::NotFound);
    }
    let me = me()?.id;
    match find(&me, name)? {
        Some(calendar) => Ok(Access::own(calendar)),
        None if name == DEFAULT => Ok(Access::own(default(&me)?)),
        None => Err(Fault::NotFound),
    }
}

pub fn by_id(id: &str) -> Outcome<Access> {
    let id: Id = id.parse().map_err(|_| Fault::NotFound)?;
    let calendar = Calendar::find(id)?.ok_or(Fault::NotFound)?;
    if calendar.owner == me()?.id {
        return Ok(Access::own(calendar));
    }
    let role = Role::of(&calendar.resource().my_actions()?).ok_or(Fault::NotFound)?;
    Ok(Access {
        calendar,
        role,
        owner_account: None,
    })
}

pub fn create(name: &str, details: Details, components: Vec<String>) -> Outcome<Calendar> {
    check_name(name)?;
    check_texts([
        &details.title,
        &details.description,
        &details.color,
        &details.timezone,
    ])?;
    begin()?;
    let held = own()?;
    if held.iter().any(|one| one.name == name) {
        return Err(Fault::Exists);
    }
    if i64::try_from(held.len()).unwrap_or(i64::MAX) >= MOST_CALENDARS {
        return Err(Fault::Full);
    }
    let components = if components.is_empty() {
        every_component()
    } else {
        components
    };
    let title = match details.title.is_empty() {
        true => name.to_owned(),
        false => details.title,
    };
    let details = Details { title, ..details };
    add(&me()?.id, name, details, components).map_err(|error| match error.kind() {
        ErrorKind::Conflict => Fault::Exists,
        _ => error.into(),
    })
}

pub fn update(calendar: &Calendar, patch: Patch) -> Outcome<()> {
    let title = patch.title.as_ref().unwrap_or(&calendar.title);
    let description = patch.description.as_ref().unwrap_or(&calendar.description);
    let color = patch.color.as_ref().unwrap_or(&calendar.color);
    let timezone = patch.timezone.as_ref().unwrap_or(&calendar.timezone);
    check_texts([title, description, color, timezone])?;
    let statement = db::statement(
        r#"UPDATE "calendar" SET "title" = $2, "description" = $3, "color" = $4, "timezone" = $5
           WHERE "id" = $1"#,
    );
    let changed = statement
        .bind(calendar.id)
        .bind(title.clone())
        .bind(description.clone())
        .bind(color.clone())
        .bind(timezone.clone())
        .execute()?;
    if changed == 0 {
        return Err(Fault::NotFound);
    }
    Ok(())
}

pub fn delete(calendar: &Calendar) -> Outcome<()> {
    if calendar.is_default() {
        return Err(Fault::Denied("The first calendar cannot be deleted"));
    }
    close_for_search(calendar.id)?;
    Calendar::delete(calendar.id)?;
    calendar.resource().unregister()?;
    Ok(())
}
