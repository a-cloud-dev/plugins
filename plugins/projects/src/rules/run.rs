use acloud::prelude::*;

use super::{RuleRun, Step, act, check, reach};
use crate::access::{self, Visible};
use crate::dates;
use crate::search::run;
use crate::tables::{Issue, NewRuleLog, Project, Rule, RuleLog};

const DAILY_ISSUES: usize = 200;
const KEPT_DAYS: i64 = 30;

struct Running<'a> {
    rule: &'a Rule,
    projects: Vec<i64>,
    visible: Visible,
}

const TARGETS: &str = r#"SELECT i."id" FROM "issue" i WHERE i."project_id" IN (SELECT cast(jsonb_array_elements_text($2) AS bigint)) AND i."archived_at" IS NULL AND (
    ($3 = 'children' AND i."parent_id" = $1)
    OR ($3 = 'parent' AND i."id" = (SELECT c."parent_id" FROM "issue" c WHERE c."id" = $1))
    OR ($3 = 'linked' AND i."id" IN (
      SELECT CASE WHEN l."from_id" = $1 THEN l."to_id" ELSE l."from_id" END
      FROM "issue_link" l WHERE l."from_id" = $1 OR l."to_id" = $1)))
  ORDER BY i."id" LIMIT 100"#;

impl Running<'_> {
    fn targets(&self, issue: i64, scope: &str) -> Result<Vec<i64>> {
        if scope == "issue" {
            return Ok(vec![issue]);
        }
        let statement = acloud::db::statement(TARGETS)
            .bind(issue)
            .bind(Json(self.projects.clone()))
            .bind(scope.to_owned());
        crate::planning::ids(statement)
    }

    fn fits(&self, issue: i64, query: &str) -> Result<bool> {
        if query.is_empty() {
            return Ok(true);
        }
        let Some(issue) = Issue::find(Id::from(issue))? else {
            return Ok(false);
        };
        let project = Project::get(Id::from(issue.project_id))?;
        let text = format!("key = {}-{} AND ({query})", project.key, issue.number);
        Ok(!run::every(&text, &self.visible)?.is_empty())
    }

    fn step(&self, issue: i64, step: &Step) -> Result<Option<Vec<String>>> {
        let mut fitting = Vec::new();
        for target in self.targets(issue, &step.scope)? {
            if self.fits(target, &step.query)? {
                fitting.push(target);
            }
        }
        if fitting.is_empty() {
            return Ok(None);
        }
        for target in fitting {
            for action in &step.actions {
                act::on(&self.rule.name, target, action)?;
            }
        }
        Ok(Some(
            step.actions.iter().map(|one| one.kind.clone()).collect(),
        ))
    }

    fn steps(&self, issue: i64) -> Result<Vec<String>> {
        let mut done = Vec::new();
        if !self.fits(issue, &self.rule.query)? {
            return Ok(done);
        }
        let mut was_met = false;
        for step in &self.rule.steps.0 {
            if step.otherwise && was_met {
                continue;
            }
            let kinds = self.step(issue, step)?;
            was_met = kinds.is_some();
            done.extend(kinds.unwrap_or_default());
        }
        done.dedup();
        Ok(done)
    }
}

fn one(rule: &Rule, issue: i64, projects: &[i64]) -> Result<()> {
    let running = Running {
        rule,
        projects: projects.to_vec(),
        visible: check::inside(projects)?,
    };
    let (outcome, detail) = match access::acting_as(&rule.created_by, || running.steps(issue)) {
        Ok(done) if done.is_empty() => ("none", String::new()),
        Ok(done) => ("done", done.join(",")),
        Err(error) if error.kind().status() < 500 => ("failed", error.message().to_owned()),
        Err(error) => return Err(error),
    };
    RuleLog::insert(NewRuleLog {
        project_id: rule.project_id,
        rule_id: rule.id.get(),
        issue_id: issue,
        at: dates::now(),
        outcome: outcome.to_owned(),
        detail,
    })?;
    Ok(())
}

fn hears(rule: &Rule, issue: &Issue, wanted: &RuleRun) -> Result<bool> {
    let status = match rule.to_status_id {
        Some(status) => reach::status_in(issue.project_id, status)? == Some(issue.status_id),
        None => true,
    };
    let field = rule
        .field
        .as_ref()
        .is_none_or(|f| wanted.fields.contains(f));
    Ok(status && field)
}

pub fn apply(wanted: &RuleRun) -> Result<()> {
    let Some(issue) = Issue::find(Id::from(wanted.issue))? else {
        return Ok(());
    };
    if issue.archived_at.is_some() {
        return Ok(());
    }
    let own = Rule::query()
        .filter(Rule::PROJECT_ID.eq(issue.project_id))
        .order_by("id")
        .all()?;
    let rules = own
        .into_iter()
        .chain(reach::from_elsewhere(issue.project_id)?)
        .filter(|rule| rule.enabled && rule.event == wanted.event);
    for rule in rules {
        let projects = reach::of(&rule)?;
        if projects.contains(&issue.project_id) && hears(&rule, &issue, wanted)? {
            one(&rule, wanted.issue, &projects)?;
        }
    }
    Ok(())
}

pub fn daily() -> Result<()> {
    let oldest = dates::now() - KEPT_DAYS * dates::DAY;
    acloud::db::statement(r#"DELETE FROM "rule_log" WHERE "at" < $1"#)
        .bind(oldest)
        .execute()?;
    let rules = Rule::query()
        .filter(Rule::EVENT.eq("daily".to_owned()))
        .filter(Rule::ENABLED.eq(true))
        .order_by("id")
        .all()?;
    for rule in rules {
        let projects = reach::of(&rule)?;
        if projects.is_empty() {
            continue;
        }
        let visible = check::inside(&projects)?;
        let found = access::acting_as(&rule.created_by, || run::every(&rule.query, &visible));
        let mut issues = match found {
            Err(error) if error.kind().status() < 500 => {
                acloud::log::warn!("rule {} has no valid condition", rule.id);
                continue;
            }
            other => other?,
        };
        issues.sort_unstable();
        issues.truncate(DAILY_ISSUES);
        issues
            .iter()
            .try_for_each(|issue| one(&rule, *issue, &projects))?;
    }
    Ok(())
}
