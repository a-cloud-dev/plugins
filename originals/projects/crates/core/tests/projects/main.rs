#![expect(dead_code, clippy::expect_used)]

#[path = "../it/common.rs"]
mod common;

use acloud_core::Error;
use acloud_core::projects::model::{IssueDetail, IssuePatch, NewIssue, Project, Role};
use acloud_core::projects::{MoveTo, NewProject};
use common::*;
use sqlx::PgPool;

async fn project(w: &World, owner: i64, key: &str, kind: &str) -> Project {
    w.cloud
        .projects
        .create(
            owner,
            &NewProject {
                key: key.to_owned(),
                name: format!("Project {key}"),
                kind: kind.to_owned(),
                color: None,
                lead_id: None,
                description: None,
            },
        )
        .await
        .expect("project")
}

async fn type_id(w: &World, owner: i64, project: i64, name: &str) -> i64 {
    let config = w
        .cloud
        .projects
        .config(owner, project)
        .await
        .expect("config");
    config
        .types
        .iter()
        .find(|t| t.name == name)
        .expect("type")
        .id
}

async fn issue(w: &World, user: i64, project: &Project, summary: &str) -> IssueDetail {
    let task = type_id(w, user, project.id, "Task").await;
    w.cloud
        .projects
        .create_issue(
            user,
            project.id,
            &NewIssue {
                type_id: task,
                summary: summary.to_owned(),
                ..NewIssue::default()
            },
        )
        .await
        .expect("issue")
}

async fn status(w: &World, user: i64, project: i64, name: &str) -> i64 {
    let config = w
        .cloud
        .projects
        .config(user, project)
        .await
        .expect("config");
    config
        .statuses
        .iter()
        .find(|s| s.name == name)
        .expect("status")
        .id
}

async fn invite(w: &World, admin: i64, project: i64, user: i64, role: Role) {
    w.cloud
        .projects
        .set_member(admin, project, Some(user), None, role)
        .await
        .expect("member");
}

mod keys_access;
mod workflow;
