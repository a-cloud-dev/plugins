use acloud::prelude::*;

use crate::edit;
use crate::language::refuse;
use crate::state::{Look, Sitting};
use crate::text::key;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Detail {
    pub person: Option<String>,
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub place: Option<String>,
    pub since: Option<String>,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Later {
    pub title: Option<String>,
    pub department: Option<String>,
    pub place: Option<String>,
    pub lead: Option<i64>,
    pub second: Option<i64>,
    pub deputy: Option<i64>,
    pub roles: Option<Vec<String>>,
    pub joined: Vec<Sitting>,
    pub left: Vec<Detail>,
    pub details: Vec<Detail>,
}

fn is_same(one: &Sitting, person: Option<&String>, name: &str) -> bool {
    match (&one.person, person) {
        (None, None) => key(&one.name) == key(name),
        (held, wanted) => held.as_ref() == wanted,
    }
}

fn changed<T: PartialEq + Clone>(before: &T, after: &T) -> Option<T> {
    (before != after).then(|| after.clone())
}

fn link(before: Option<i64>, after: Option<i64>) -> Option<i64> {
    (before != after).then(|| after.unwrap_or(0))
}

fn detail(before: &Sitting, after: &Sitting) -> Detail {
    Detail {
        person: after.person.clone(),
        name: after.name.clone(),
        address: changed(&before.address, &after.address),
        phone: changed(&before.phone, &after.phone),
        place: changed(&before.place, &after.place),
        since: changed(&before.since, &after.since),
    }
}

impl Detail {
    fn put(&self, one: &mut Sitting) {
        for (field, wanted) in [
            (&mut one.address, &self.address),
            (&mut one.phone, &self.phone),
            (&mut one.place, &self.place),
            (&mut one.since, &self.since),
        ] {
            if let Some(wanted) = wanted {
                field.clone_from(wanted);
            }
        }
    }
}

impl Later {
    pub fn between(before: &Look, after: &Look) -> Self {
        let find = |all: &[Sitting], one: &Sitting| {
            let mut all = all.iter();
            all.find(|held| is_same(held, one.person.as_ref(), &one.name))
                .cloned()
        };
        let mut later = Self {
            title: changed(&before.title, &after.title),
            department: changed(&before.department, &after.department),
            place: changed(&before.place, &after.place),
            lead: link(before.lead, after.lead),
            second: link(before.second, after.second),
            deputy: link(before.deputy, after.deputy),
            roles: changed(&before.roles, &after.roles),
            ..Self::default()
        };
        for one in &after.holders {
            match find(&before.holders, one) {
                None => later.joined.push(one.clone()),
                Some(held) if held != *one => later.details.push(detail(&held, one)),
                Some(_) => {}
            }
        }
        for one in &before.holders {
            if find(&after.holders, one).is_none() {
                later.left.push(detail(one, one));
            }
        }
        later
    }

    pub fn on(&self, look: &Look) -> Result<Look> {
        let mut next = look.clone();
        for (field, wanted) in [
            (&mut next.title, &self.title),
            (&mut next.department, &self.department),
            (&mut next.place, &self.place),
        ] {
            if let Some(wanted) = wanted {
                field.clone_from(wanted);
            }
        }
        for (field, wanted) in [
            (&mut next.lead, self.lead),
            (&mut next.second, self.second),
            (&mut next.deputy, self.deputy),
        ] {
            if let Some(wanted) = wanted {
                *field = edit::chosen(wanted);
            }
        }
        if let Some(roles) = &self.roles {
            next.roles.clone_from(roles);
        }
        self.seat(&mut next.holders)?;
        edit::whole(next)
    }

    fn seat(&self, holders: &mut Vec<Sitting>) -> Result<()> {
        for gone in &self.left {
            holders.retain(|one| !is_same(one, gone.person.as_ref(), &gone.name));
        }
        for wanted in &self.details {
            let mut held = holders.iter_mut();
            let found = held.find(|one| is_same(one, wanted.person.as_ref(), &wanted.name));
            let one = found.ok_or_else(|| {
                refuse(
                    "The person is no longer in this position",
                    "Die Person hat diese Stelle nicht mehr",
                )
            })?;
            wanted.put(one);
        }
        for one in &self.joined {
            let is_there = |held: &Sitting| is_same(held, one.person.as_ref(), &one.name);
            if !holders.iter().any(is_there) {
                holders.push(one.clone());
            }
        }
        Ok(())
    }
}
