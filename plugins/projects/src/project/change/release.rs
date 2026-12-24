use acloud::http::Json;
use acloud::prelude::*;

use super::types::{ConfigChange, Team};
use super::{carry, owned, taken};
use crate::access::{self, Level};
use crate::project::directory;
use crate::tables::{Approver, FixVersion, Issue, IssueVersion, NewFixVersion};
use crate::{dates, fail, input, rules, signals};

const MOST_APPROVERS: usize = 20;
pub const OPEN: &str = "open";

fn version_of(project: i64, id: i64) -> Result<FixVersion> {
    owned(FixVersion::find(Id::from(id))?.filter(|v| v.project_id == project))
}

fn optional_date(text: Option<String>) -> Result<Option<String>> {
    text.filter(|t| !t.is_empty())
        .map(|t| dates::checked_date(&t))
        .transpose()
}

fn joined(project: i64, version: &mut FixVersion, team: Team) -> Result<Vec<String>> {
    if team.approvers.len() > MOST_APPROVERS {
        return Err(fail::invalid(
            "A release has at most 20 approvers.",
            "Ein Release hat höchstens 20 Personen für die Freigabe.",
        ));
    }
    let held = version.approvers.take().map(|held| held.0);
    let held = held.unwrap_or_default();
    let mut added = Vec::new();
    let mut approvers: Vec<Approver> = Vec::new();
    for person in team.approvers {
        if approvers.iter().any(|known| known.person == person) {
            continue;
        }
        if let Some(known) = held.iter().find(|known| known.person == person) {
            approvers.push(known.clone());
            continue;
        }
        if !access::may(project, &person, Level::Viewer)? {
            return Err(fail::invalid(
                "This person cannot open the project.",
                "Diese Person kann das Projekt nicht öffnen.",
            ));
        }
        added.push(person.clone());
        approvers.push(Approver {
            person,
            state: OPEN.to_owned(),
            at: None,
        });
    }
    let driver = team.driver_id.filter(|person| !person.is_empty());
    if driver != version.driver_id {
        version.driver_id = driver
            .map(|person| crate::issue::fields::assignee(project, &person))
            .transpose()?;
    }
    version.approvers = Some(Json(approvers));
    Ok(added)
}

fn staffed(project: i64, mut version: FixVersion, team: Option<Team>) -> Result<()> {
    let Some(team) = team else {
        return taken(version.update()).map(drop);
    };
    let added = joined(project, &mut version, team)?;
    let version = taken(version.update())?;
    let key = directory::view(project)?.key;
    signals::ask_approval(project, &key, &version.name, &added)
}

fn carry_open(version: &FixVersion, to: i64) -> Result<()> {
    let target = version_of(version.project_id, to)?;
    if target.id == version.id || target.released || target.archived {
        return Err(fail::invalid(
            "Choose another release that is still open.",
            "Bitte ein anderes, noch offenes Release wählen.",
        ));
    }
    carry::open(version.id.get(), to)
}

fn announced(version: &FixVersion, event: &str) -> Result<()> {
    let told = [
        ("version", version.name.as_str()),
        ("goal", version.description.as_str()),
    ];
    rules::alone::announce(version.project_id, event, &told)
}

fn publish(mut version: FixVersion, released: bool) -> Result<()> {
    let is_news = released && !version.released;
    version.released = released;
    let version = version.update()?;
    if !is_news {
        return Ok(());
    }
    announced(&version, "released")?;
    rules::queue_many(version.project_id, "released", || {
        let held = IssueVersion::query()
            .filter(IssueVersion::VERSION_ID.eq(version.id.get()))
            .all()?;
        let ids = held.iter().map(|row| Id::from(row.issue_id));
        Issue::query().filter(Issue::ID.is_in(ids)).all()
    })
}

fn delete(project: i64, id: i64) -> Result<()> {
    FixVersion::delete(version_of(project, id)?.id)?;
    crate::project::passing::settle(project)
}

pub(super) fn change(project: i64, change: ConfigChange) -> Result<()> {
    match change {
        ConfigChange::AddVersion {
            name,
            start_date,
            release_date,
            description,
            team,
        } => {
            let made = taken(FixVersion::insert(NewFixVersion {
                project_id: project,
                name: input::name(&name, 60)?,
                start_date: optional_date(start_date)?,
                release_date: optional_date(release_date)?,
                description: input::short(&description, 2000)?,
                released: false,
                archived: false,
                driver_id: None,
                approvers: None,
            }))?;
            announced(&made, "versionCreated")?;
            staffed(project, made, team)
        }
        ConfigChange::UpdateVersion {
            id,
            name,
            start_date,
            release_date,
            description,
            team,
        } => {
            let mut version = version_of(project, id)?;
            version.name = input::name(&name, 60)?;
            version.start_date = optional_date(start_date)?;
            version.release_date = optional_date(release_date)?;
            version.description = input::short(&description, 2000)?;
            staffed(project, version, team)
        }
        ConfigChange::ReleaseVersion {
            id,
            released,
            move_to,
            release_date,
        } => {
            let mut version = version_of(project, id)?;
            if let Some(to) = move_to.filter(|_| released) {
                carry_open(&version, to)?;
            }
            if let Some(day) = optional_date(release_date)? {
                version.release_date = Some(day);
            }
            publish(version, released)
        }
        ConfigChange::ArchiveVersion { id, archived } => {
            let mut version = version_of(project, id)?;
            version.archived = archived;
            version.update().map(drop)
        }
        ConfigChange::DeleteVersion { id } => delete(project, id),
        _ => Err(fail::not_found()),
    }
}

pub fn decide(project: i64, id: i64, state: &str) -> Result<()> {
    access::require(project, Level::Viewer)?;
    if ![OPEN, "approved", "declined"].contains(&state) {
        return Err(fail::not_found());
    }
    let mut version = version_of(project, id)?;
    let person = access::person();
    let mut approvers = version.approvers.take().map(|held| held.0);
    let own = approvers.iter_mut().flatten();
    let Some(own) = own.into_iter().find(|entry| entry.person == person) else {
        return Err(fail::invalid(
            "You are not asked to approve this release.",
            "Du sollst dieses Release nicht freigeben.",
        ));
    };
    own.state = state.to_owned();
    own.at = (state != OPEN).then(dates::now);
    version.approvers = approvers.map(Json);
    version.update()?;
    signals::members_changed(project)
}
