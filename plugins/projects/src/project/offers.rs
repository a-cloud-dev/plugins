use std::collections::{BTreeMap, BTreeSet, HashMap};

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::config::TransitionView;
use super::{members, workflow};
use crate::access::{self, Level};
use crate::issue::rows::IssueRow;
use crate::project::members::Person;
use crate::rules;
use crate::tables::{Issue, Project};

const LAST_STEPS: &str = r#"SELECT DISTINCT ON ("issue_id") "issue_id", "actor_id" FROM "activity"
  WHERE "field" = 'status'
    AND "issue_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
  ORDER BY "issue_id", "id" DESC"#;

#[acloud::data]
#[derive(Clone)]
pub struct Offer {
    pub to: Vec<i64>,
    pub issues: Vec<i64>,
}

#[acloud::data]
pub struct Crew {
    pub projects: Vec<i64>,
    pub people: Vec<Person>,
}

#[derive(Default)]
pub struct Facts {
    movers: HashMap<i64, String>,
    fitting: HashMap<(i64, String), Option<BTreeSet<i64>>>,
}

impl Facts {
    pub fn of(issues: &[Issue], ways: &[Vec<TransitionView>]) -> Result<Self> {
        let mut facts = Self::default();
        let mut moved = BTreeSet::new();
        let mut asked: BTreeMap<(i64, String), Vec<&Issue>> = BTreeMap::new();
        for (issue, open) in issues.iter().zip(ways) {
            for gate in open.iter().filter_map(|way| way.gate.as_ref()) {
                if gate.except == "mover" {
                    moved.insert(issue.id.get());
                }
                if !gate.query.is_empty() {
                    let wanted = asked.entry((issue.project_id, gate.query.clone()));
                    wanted.or_default().push(issue);
                }
            }
        }
        if !moved.is_empty() {
            let found: Vec<(i64, String)> = acloud::db::statement(LAST_STEPS)
                .bind(Json(json!(moved)))
                .rows()?;
            facts.movers = found.into_iter().collect();
        }
        for ((project, query), issues) in asked {
            let key = Project::get(Id::from(project))?.key;
            let fitting = rules::fitting_of(&issues, &key, &query).ok();
            facts.fitting.insert((project, query), fitting);
        }
        Ok(facts)
    }

    pub fn moved_by(&self, issue: &Issue, person: &str) -> bool {
        self.movers
            .get(&issue.id.get())
            .is_some_and(|who| who == person)
    }

    pub fn fits(&self, issue: &Issue, query: &str) -> bool {
        let found = self.fitting.get(&(issue.project_id, query.to_owned()));
        found
            .and_then(Option::as_ref)
            .is_none_or(|ids| ids.contains(&issue.id.get()))
    }
}

pub fn permitted(issues: &[Issue]) -> Result<Vec<Vec<TransitionView>>> {
    let ways = issues
        .iter()
        .map(|issue| workflow::next(issue.project_id, issue.type_id, issue.status_id))
        .collect::<Result<Vec<_>>>()?;
    let facts = Facts::of(issues, &ways)?;
    let mut open = Vec::with_capacity(ways.len());
    for (issue, ways) in issues.iter().zip(ways) {
        let mut admitted = Vec::with_capacity(ways.len());
        for way in ways {
            let gate = way.gate.as_ref();
            if gate.map_or(Ok(true), |gate| gate.admits(issue, &facts))? {
                admitted.push(way);
            }
        }
        open.push(admitted);
    }
    Ok(open)
}

fn targets(ways: &[TransitionView]) -> Vec<i64> {
    ways.iter().map(|way| way.to_status_id).collect()
}

fn alike(rows: &[IssueRow]) -> BTreeMap<(i64, i64, i64), Vec<i64>> {
    let mut groups: BTreeMap<_, Vec<i64>> = BTreeMap::new();
    for row in rows.iter().filter(|row| !row.archived) {
        let group = (row.project_id, row.type_id, row.status_id);
        groups.entry(group).or_default().push(row.id);
    }
    groups
}

pub fn of(rows: &[IssueRow]) -> Result<Vec<Offer>> {
    let mut shared: BTreeMap<Vec<i64>, Vec<i64>> = BTreeMap::new();
    let mut gated = Vec::new();
    for ((project, kind, status), issues) in alike(rows) {
        if access::level(project)? < Some(Level::Member) {
            continue;
        }
        let ways = workflow::next(project, kind, status)?;
        if ways.iter().any(|way| way.gate.is_some()) {
            gated.extend(issues.into_iter().map(Id::from));
            continue;
        }
        shared.entry(targets(&ways)).or_default().extend(issues);
    }
    if !gated.is_empty() {
        let issues = Issue::query().filter(Issue::ID.is_in(gated)).all()?;
        for (issue, ways) in issues.iter().zip(permitted(&issues)?) {
            let entry = shared.entry(targets(&ways)).or_default();
            entry.push(issue.id.get());
        }
    }
    let offers = shared.into_iter();
    Ok(offers.map(|(to, issues)| Offer { to, issues }).collect())
}

pub fn crews(rows: &[IssueRow]) -> Result<Vec<Crew>> {
    let projects: BTreeSet<i64> = rows.iter().map(|row| row.project_id).collect();
    let mut crews: Vec<Crew> = Vec::new();
    for project in projects {
        if access::level(project)? < Some(Level::Member) {
            continue;
        }
        let people = members::people_who_may(project, "", Level::Member)?;
        let same = |crew: &&mut Crew| {
            let ids =
                |people: &[Person]| people.iter().map(|one| one.id.clone()).collect::<Vec<_>>();
            ids(&crew.people) == ids(&people)
        };
        match crews.iter_mut().find(same) {
            Some(crew) => crew.projects.push(project),
            None => crews.push(Crew {
                projects: vec![project],
                people,
            }),
        }
    }
    Ok(crews)
}
