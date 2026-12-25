pub mod branch;
mod github;
mod gitlab;
mod hosts;
mod keys;
mod read;
mod record;
pub mod sources;
mod way;

use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::tables::CodeItem;

const SHOWN: usize = 100;

pub struct Repository<'a> {
    pub name: &'a str,
    pub page: &'a str,
}

pub struct Happened {
    pub kind: &'static str,
    pub reference: String,
    pub title: String,
    pub url: String,
    pub state: &'static str,
    pub author: String,
    pub at: Option<i64>,
    pub names: String,
    pub commit: String,
}

#[acloud::data]
pub struct CodeView {
    pub id: i64,
    pub kind: String,
    pub reference: String,
    pub title: String,
    pub url: String,
    pub state: String,
    pub author: String,
    pub at: i64,
}

pub fn list(issue: i64) -> Result<Vec<CodeView>> {
    let mut found = CodeItem::query()
        .filter(CodeItem::ISSUE_ID.eq(issue))
        .order_by_desc("at")
        .all()?;
    found.truncate(SHOWN);
    Ok(found
        .into_iter()
        .map(|item| CodeView {
            id: item.id.get(),
            kind: item.kind,
            reference: item.reference,
            title: item.title,
            url: item.url,
            state: item.state,
            author: item.author,
            at: item.at,
        })
        .collect())
}

#[acloud::webhooks]
mod outside {
    use super::{Id, Result, Value, github, gitlab, record, way};

    #[webhook]
    fn rule(rule: Id, report: Value) -> Result<()> {
        crate::rules::called::hear(rule, &report)
    }

    #[webhook]
    fn git(project: Id, report: Value) -> Result<()> {
        record::hear(
            project,
            "git",
            &github::repository(&report),
            &github::read(&report),
            &way::steps(&report),
        )
    }

    #[webhook]
    fn gitlab(project: Id, report: Value) -> Result<()> {
        record::hear(
            project,
            "gitlab",
            &gitlab::repository(&report),
            &gitlab::read(&report),
            &way::steps(&report),
        )
    }
}
