use acloud::ErrorKind;
use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Share};

use crate::access::{self, Level};
use crate::tables::Project;
use crate::{fail, names, once, signals};

const CANDIDATES: u32 = 20;
const MOST_LISTED: usize = 300;
const MENTIONABLE: usize = 8;

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct MemberView {
    pub id: i64,
    pub user_id: Option<String>,
    pub group_id: Option<String>,
    pub everyone: bool,
    pub name: String,
    pub role: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct SetMember {
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub group_id: Option<String>,
    pub role: String,
}

#[acloud::data]
#[derive(Clone)]
pub struct Person {
    pub id: String,
    pub name: String,
}

#[acloud::data]
#[derive(Clone)]
pub struct Colleague {
    pub id: String,
    pub name: String,
    pub role: String,
}

#[acloud::data]
pub struct Candidates {
    pub people: Vec<Person>,
    pub groups: Vec<Person>,
}

fn level_of(share: &Share) -> Option<Level> {
    Level::of_actions(&share.actions)
}

fn views(shares: Vec<Share>) -> Result<Vec<MemberView>> {
    let wanted = shares.iter().map(|s| s.grantee.clone());
    let wanted: Vec<Grantee> = wanted.filter(|who| !access::is_everyone(who)).collect();
    let parties = directory::lookup(&wanted)?;
    let name_of = |grantee: &Grantee| {
        parties
            .iter()
            .find(|p| &p.grantee() == grantee)
            .map_or_else(String::new, |p| p.name.clone())
    };
    let mut views: Vec<MemberView> = shares
        .iter()
        .filter_map(|share| {
            let (user_id, group_id) = access::party(&share.grantee);
            Some(MemberView {
                id: share.id,
                user_id,
                group_id,
                everyone: access::is_everyone(&share.grantee),
                name: name_of(&share.grantee),
                role: level_of(share)?.word().to_owned(),
            })
        })
        .collect();
    views.sort_by_key(|m| m.name.to_lowercase());
    Ok(views)
}

pub fn list(project: i64) -> Result<Vec<MemberView>> {
    access::require(project, Level::Admin)?;
    views(Project::item(project).shares()?)
}

fn keeps_an_administrator(shares: &[Share], leaving: &Grantee) -> Result<()> {
    let is_left = shares
        .iter()
        .any(|s| &s.grantee != leaving && level_of(s) == Some(Level::Admin));
    if is_left {
        return Ok(());
    }
    Err(fail::invalid(
        "A project needs one administrator.",
        "Ein Projekt braucht mindestens einen Administrator.",
    ))
}

fn newcomer(user: Option<String>, group: Option<String>) -> Result<Grantee> {
    let grantee = access::grantee(user, group)?;
    if directory::lookup(std::slice::from_ref(&grantee))?.is_empty() {
        return Err(fail::invalid(
            "This person or group does not exist.",
            "Diese Person oder Gruppe gibt es nicht.",
        ));
    }
    Ok(grantee)
}

pub fn set(project: i64, input: SetMember) -> Result<Vec<MemberView>> {
    let (own, _) = access::project(project, Level::Admin)?;
    let level = Level::parse(&input.role)?;
    let item = Project::item(project);
    let shares = item.shares()?;
    let held = shares.iter().find(|share| Some(share.id) == input.id);
    let grantee = match (held, input.id) {
        (Some(share), _) => share.grantee.clone(),
        (None, Some(_)) => return Err(fail::not_found()),
        (None, None) => newcomer(input.user_id, input.group_id)?,
    };
    if level != Level::Admin {
        keeps_an_administrator(&shares, &grantee)?;
    }
    let is_new = shares.iter().all(|share| share.grantee != grantee);
    item.share(&grantee, level.actions())?;
    if let (true, Grantee::User(person)) = (is_new, &grantee) {
        signals::welcome(&own, person)?;
    }
    signals::members_changed(project)?;
    list(project)
}

pub fn remove(project: i64, share: i64) -> Result<Vec<MemberView>> {
    access::require(project, Level::Admin)?;
    let shares = Project::item(project).shares()?;
    let found = shares
        .iter()
        .find(|s| s.id == share)
        .ok_or_else(fail::not_found)?;
    keeps_an_administrator(&shares, &found.grantee)?;
    sharing::revoke(share)?;
    signals::members_changed(project)?;
    list(project)
}

fn person(party: Party) -> Person {
    Person {
        id: party.id,
        name: party.name,
    }
}

fn alike(text: &str) -> Result<Vec<Party>> {
    let short: String = text.chars().take(50).collect();
    let mut found = directory::find(crate::input::to_find(&short), CANDIDATES)?;
    let addressed = names::at_address(text)?;
    if let Some(party) = addressed.filter(|party| found.iter().all(|one| one.id != party.id)) {
        found.insert(0, party);
    }
    Ok(found)
}

pub fn candidates(project: i64, text: &str) -> Result<Candidates> {
    access::require(project, Level::Admin)?;
    let taken: Vec<Grantee> = Project::item(project)
        .shares()?
        .into_iter()
        .map(|s| s.grantee)
        .collect();
    let (groups, people): (Vec<Party>, Vec<Party>) = alike(text)?
        .into_iter()
        .filter(|p| !taken.contains(&p.grantee()))
        .partition(|p| p.kind == PartyKind::Group);
    Ok(Candidates {
        people: people.into_iter().map(person).collect(),
        groups: groups.into_iter().map(person).collect(),
    })
}

pub fn everyone(text: &str) -> Result<Candidates> {
    let (groups, people): (Vec<Party>, Vec<Party>) = alike(text)?
        .into_iter()
        .partition(|p| p.kind == PartyKind::Group);
    Ok(Candidates {
        people: people.into_iter().map(person).collect(),
        groups: groups.into_iter().map(person).collect(),
    })
}

const WORKING: &str = r#"SELECT "lead_id" FROM "project" WHERE "id" = $1 AND "lead_id" IS NOT NULL
    UNION SELECT "assignee_id" FROM "issue" WHERE "project_id" = $1 AND "assignee_id" IS NOT NULL
    UNION SELECT "reporter_id" FROM "issue" WHERE "project_id" = $1 AND "reporter_id" IS NOT NULL
    LIMIT 100"#;

fn working(project: i64) -> Result<Vec<String>> {
    let found: Vec<(String,)> = acloud::db::statement(WORKING).bind(project).rows()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

#[derive(Clone)]
struct Holder {
    person: String,
    level: Level,
}

fn holders(project: i64) -> Result<Option<Vec<Holder>>> {
    let found = match Project::item(project).people_and_actions() {
        Err(error) if error.kind() == ErrorKind::Limit => return Ok(None),
        found => found?,
    };
    if found.len() > MOST_LISTED {
        return Ok(None);
    }
    let held = found.into_iter().filter_map(|one| {
        Some(Holder {
            level: Level::of_actions(&one.actions)?,
            person: one.person,
        })
    });
    Ok(Some(held.collect()))
}

fn among(project: i64, people: &[String]) -> Result<Vec<Holder>> {
    let item = Project::item(project);
    let mut found: Vec<Holder> = Vec::new();
    for level in [Level::Admin, Level::Member, Level::Viewer] {
        for person in item.who_may(level.action(), people)? {
            if found.iter().all(|held| held.person != person) {
                found.push(Holder { person, level });
            }
        }
    }
    Ok(found)
}

fn hits(text: &str) -> Result<Vec<String>> {
    let found = directory::find(crate::input::to_find(text), CANDIDATES)?.into_iter();
    let people = found.filter(|party| party.kind == PartyKind::User);
    Ok(people.map(|party| party.id).collect())
}

fn reachable(project: i64, text: &str) -> Result<Vec<Colleague>> {
    let all = once::of(format!("holders:{project}"), || holders(project))?;
    let hits = match text.is_empty() && all.is_some() {
        true => Vec::new(),
        false => hits(text)?,
    };
    let held = match all {
        Some(held) => held,
        None => among(project, &[working(project)?, hits.clone()].concat())?,
    };
    let wanted: Vec<Grantee> = held
        .iter()
        .map(|one| Grantee::User(one.person.clone()))
        .collect();
    let level = |id: &String| held.iter().find(|one| &one.person == id);
    let fits = |party: &Party| {
        text.is_empty() || hits.contains(&party.id) || crate::input::contains(&party.name, text)
    };
    Ok(directory::lookup(&wanted)?
        .into_iter()
        .filter(fits)
        .filter_map(|party| {
            Some(Colleague {
                role: level(&party.id)?.level.word().to_owned(),
                id: party.id,
                name: party.name,
            })
        })
        .collect())
}

pub fn crew(project: i64) -> Result<Vec<Colleague>> {
    access::require(project, Level::Viewer)?;
    let mut found = reachable(project, "")?;
    found.sort_by_key(|one| one.name.to_lowercase());
    Ok(found)
}

pub fn people_who_may(project: i64, text: &str, level: Level) -> Result<Vec<Person>> {
    let key = format!("people:{project}:{}:{text}", level.word());
    once::of(key, || read_people_who_may(project, text, level))
}

fn known_people(text: &str) -> Result<Vec<Person>> {
    let found = names::alike(text)?.into_iter();
    Ok(found.map(|(id, name)| Person { id, name }).collect())
}

fn read_people_who_may(project: i64, text: &str, level: Level) -> Result<Vec<Person>> {
    let mut users = match access::is_acting() {
        true => {
            let known = known_people(text)?;
            let ids: Vec<String> = known.iter().map(|one| one.id.clone()).collect();
            let allowed = Project::item(project).who_may(level.action(), &ids)?;
            let may = |one: &Person| allowed.contains(&one.id);
            known.into_iter().filter(may).collect()
        }
        false => reachable(project, text)?
            .into_iter()
            .filter(|one| Level::parse(&one.role).is_ok_and(|held| held >= level))
            .map(|one| Person {
                id: one.id,
                name: one.name,
            })
            .collect::<Vec<_>>(),
    };
    users.sort_by_key(|person| person.name.to_lowercase());
    Ok(users)
}

pub fn named(project: i64, text: &str) -> Result<Option<String>> {
    if let Some(party) = names::at_address(text)? {
        let may = access::may(project, &party.id, Level::Member)?;
        return Ok(may.then_some(party.id));
    }
    let short: String = text.chars().take(50).collect();
    let found = people_who_may(project, &short, Level::Member)?;
    let fits = |person: &Person| person.name.to_lowercase() == text.to_lowercase();
    let mut same = found.into_iter().filter(fits);
    let first = same.next().filter(|_| same.next().is_none());
    Ok(first.map(|person| person.id))
}

pub fn mentionable(project: i64, text: &str) -> Result<Vec<Person>> {
    access::require(project, Level::Viewer)?;
    let text: String = text.chars().take(50).collect();
    let mut found = people_who_may(project, &text, Level::Viewer)?;
    found.truncate(MENTIONABLE);
    Ok(found)
}
