use acloud::directory::{self, PartyKind};
use acloud::prelude::*;
use acloud::sharing::Share;
use acloud::{live, sharing};

use crate::access::Reach;
use crate::language::{refuse, say};
use crate::tables::{Chart, NewChart};
use crate::text::{self, NAME};
use crate::{access, find};

const FIELDS: [&str; 5] = ["place", "address", "phone", "since", "deputy"];
const MOST_CHARTS: i64 = 100;
const EVERYONE: &str = "everyone";

#[data]
pub struct NameInput {
    pub name: String,
}

#[data]
pub struct SettingsInput {
    pub name: String,
    pub leads_edit: bool,
    pub own_details: bool,
    pub hidden: Vec<String>,
}

#[data]
pub struct AccessInput {
    pub id: String,
    pub role: Option<String>,
}

#[data]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub group: bool,
    pub role: String,
}

#[data]
pub struct Access {
    pub owner: Option<Entry>,
    pub entries: Vec<Entry>,
}

fn named(name: &str) -> Result<String> {
    let name = text::line(name, NAME)?;
    if name.is_empty() {
        return Err(refuse(
            "Give the chart a name",
            "Gib dem Organigramm einen Namen",
        ));
    }
    Ok(name)
}

pub fn create(input: &NameInput) -> Result<Id> {
    if !access::is_administrator()? {
        return Err(Error::denied());
    }
    if Chart::query().count()? >= MOST_CHARTS {
        return Err(refuse(
            "There can be at most 100 charts",
            "Es kann höchstens 100 Organigramme geben",
        ));
    }
    let me = me()?;
    let zones = directory::time_zones(&[me.id.as_str()])?;
    let chart = Chart::insert(NewChart {
        name: named(&input.name)?,
        owner: me.id,
        zone: zones.into_iter().flatten().next().unwrap_or_default(),
        leads_edit: false,
        own_details: true,
        hidden: Json(Vec::new()),
        named_on: String::new(),
        made_at: Timestamp::now(),
    })?;
    let item = Chart::item(chart.id);
    item.register()?;
    item.share(&Grantee::Everyone, &["view"])?;
    Ok(chart.id)
}

pub fn set(reach: Reach, input: &SettingsInput) -> Result<()> {
    reach.require_share()?;
    let known = FIELDS.into_iter();
    let hidden = known.filter(|field| input.hidden.iter().any(|one| one == field));
    let hidden: Vec<String> = hidden.map(str::to_owned).collect();
    let is_veiled = |list: &[String]| list.iter().any(|one| one == "place");
    let is_found_anew = is_veiled(&hidden) != is_veiled(&reach.chart.hidden);
    let chart = Chart {
        name: named(&input.name)?,
        leads_edit: input.leads_edit,
        own_details: input.own_details,
        hidden: Json(hidden),
        ..reach.chart
    };
    chart.update()?;
    if is_found_anew {
        find::again(&chart)?;
    }
    live::changed(&chart)
}

pub fn delete(reach: &Reach, input: &NameInput) -> Result<()> {
    reach.require_share()?;
    if text::clean(&input.name) != reach.chart.name {
        return Err(refuse(
            "Type the name of the chart to delete it",
            "Schreib den Namen des Organigramms, um es zu löschen",
        ));
    }
    crate::import::drop_all(reach.chart.id)?;
    crate::offered::drop_all(reach.chart.id)?;
    Chart::item(reach.chart.id).unregister()?;
    Chart::delete(reach.chart.id)
}

fn key(grantee: &Grantee) -> Option<String> {
    match grantee {
        Grantee::User(id) => Some(format!("user:{id}")),
        Grantee::Group(id) => Some(format!("group:{id}")),
        Grantee::Everyone => Some(EVERYONE.to_owned()),
        _ => None,
    }
}

fn grantee(key: &str) -> Result<Grantee> {
    match key.split_once(':') {
        Some(("user", id)) => Ok(Grantee::User(id.to_owned())),
        Some(("group", id)) => Ok(Grantee::Group(id.to_owned())),
        None if key == EVERYONE => Ok(Grantee::Everyone),
        _ => Err(Error::not_found()),
    }
}

fn role(actions: &[String]) -> &'static str {
    let has = |action: &str| actions.iter().any(|one| one == action);
    match (has("share"), has("edit")) {
        (true, _) => "manage",
        (_, true) => "edit",
        _ => "view",
    }
}

fn actions(role: &str) -> Result<&'static [&'static str]> {
    match role {
        "manage" => Ok(&["view", "edit", "share"]),
        "edit" => Ok(&["view", "edit"]),
        "view" => Ok(&["view"]),
        _ => Err(Error::invalid("the role is view, edit or manage")),
    }
}

fn everyone(role: &str) -> Entry {
    Entry {
        id: EVERYONE.to_owned(),
        title: say("Everybody here", "Alle hier"),
        group: true,
        role: role.to_owned(),
    }
}

fn entry(share: &Share, names: &[directory::Party]) -> Option<Entry> {
    let role = role(&share.actions);
    if share.grantee == Grantee::Everyone {
        return Some(everyone(role));
    }
    let party = names.iter().find(|one| one.grantee() == share.grantee);
    Some(Entry {
        id: key(&share.grantee)?,
        title: party.map_or_else(|| "?".to_owned(), |party| party.name.clone()),
        group: matches!(share.grantee, Grantee::Group(_)),
        role: role.to_owned(),
    })
}

pub fn access(reach: &Reach) -> Result<Access> {
    reach.require_share()?;
    let shares = Chart::item(reach.chart.id).shares()?;
    let owner = Grantee::User(reach.chart.owner.clone());
    let mut asked: Vec<Grantee> = shares.iter().map(|share| share.grantee.clone()).collect();
    asked.retain(|one| *one != Grantee::Everyone);
    asked.push(owner.clone());
    let names = directory::lookup(&asked)?;
    let mut entries: Vec<Entry> = shares
        .iter()
        .filter(|share| share.grantee != owner)
        .filter_map(|share| entry(share, &names))
        .collect();
    entries.sort_by_key(|one| one.id != EVERYONE);
    let owner = names.iter().find(|party| party.grantee() == owner);
    Ok(Access {
        owner: owner.map(|party| Entry {
            id: format!("user:{}", party.id),
            title: party.name.clone(),
            group: false,
            role: "owner".to_owned(),
        }),
        entries,
    })
}

pub fn parties(reach: &Reach, words: &str) -> Result<Vec<Entry>> {
    reach.require_share()?;
    let all = everyone("view");
    let plain = text::key(words);
    let is_all = !plain.is_empty() && all.title.to_lowercase().starts_with(&plain);
    let mut found: Vec<Entry> = is_all.then_some(all).into_iter().collect();
    for party in directory::find(words, 12)? {
        let is_group = party.kind == PartyKind::Group;
        let kind = if is_group { "group" } else { "user" };
        found.push(Entry {
            id: format!("{kind}:{}", party.id),
            title: party.name,
            group: is_group,
            role: "view".to_owned(),
        });
    }
    Ok(found)
}

pub fn let_in(reach: &Reach, input: &AccessInput) -> Result<()> {
    reach.require_share()?;
    let to = grantee(&input.id)?;
    if to == Grantee::User(reach.chart.owner.clone()) {
        return Err(refuse(
            "The owner always has access",
            "Wem das Organigramm gehört, hat immer Zugriff",
        ));
    }
    let item = Chart::item(reach.chart.id);
    match &input.role {
        Some(role) if to == Grantee::Everyone && role != "view" => {
            return Err(refuse(
                "Everybody can only see the chart. Name the people who may change it",
                "Alle können das Organigramm nur sehen. Nenne die Personen, die es ändern dürfen",
            ));
        }
        Some(role) => {
            item.share(&to, actions(role)?)?;
        }
        None => {
            let held = item.shares()?.into_iter();
            held.filter(|share| share.grantee == to)
                .try_for_each(|share| sharing::revoke(share.id))?;
        }
    }
    live::changed(&reach.chart)
}
