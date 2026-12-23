use acloud::prelude::*;

use super::{RuleRun, Step, act, check};
use crate::access::{self, Level, Visible};
use crate::dates;
use crate::search::run;
use crate::tables::{Issue, NewRuleLog, Project, Rule, RuleLog};

const DAILY_ISSUES: usize = 200;
const KEPT_DAYS: i64 = 30;

struct Running<'a> {
    rule: &'a Rule,
    project: &'a Project,
    visible: Visible,
}

const TARGETS: &str = r#"SELECT i."id" FROM "issue" i WHERE i."project_id" = $2 AND i."archived_at" IS NULL AND (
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
            .bind(self.rule.project_id)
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
        let text = format!("key = {}-{} AND ({query})", self.project.key, issue.number);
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

fn one(rule: &Rule, issue: i64) -> Result<()> {
    if !access::may(rule.project_id, &rule.created_by, Level::Member)? {
        return Ok(());
    }
    let project = Project::get(Id::from(rule.project_id))?;
    let running = Running {
        rule,
        project: &project,
        visible: check::inside(rule.project_id)?,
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

fn hears(rule: &Rule, issue: &Issue, wanted: &RuleRun) -> bool {
    let status = rule.to_status_id.is_none_or(|s| s == issue.status_id);
    let field = rule
        .field
        .as_ref()
        .is_none_or(|f| wanted.fields.contains(f));
    status && field
}

pub fn apply(wanted: &RuleRun) -> Result<()> {
    let Some(issue) = Issue::find(Id::from(wanted.issue))? else {
        return Ok(());
    };
    if issue.archived_at.is_some() {
        return Ok(());
    }
    let rules = Rule::query()
        .filter(Rule::PROJECT_ID.eq(issue.project_id))
        .filter(Rule::EVENT.eq(wanted.event.clone()))
        .filter(Rule::ENABLED.eq(true))
        .order_by("id")
        .all()?;
    rules
        .iter()
        .filter(|rule| hears(rule, &issue, wanted))
        .try_for_each(|rule| one(rule, wanted.issue))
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
        let visible = check::inside(rule.project_id)?;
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
        issues.iter().try_for_each(|issue| one(&rule, *issue))?;
    }
    Ok(())
}
