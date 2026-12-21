use sqlx::PgPool;

use super::{IssueSummary, NewIssue, NewProject, Role};
use crate::users::NewUser;
use crate::{Cloud, Error};

#[sqlx::test]
async fn issue_summary_uses_current_project_membership(db: PgPool) {
    let dir = tempfile::tempdir().expect("data directory");
    let cloud = Cloud::with_pool(db, dir.path()).expect("cloud");
    let owner = user(&cloud, "owner").await;
    let stranger = user(&cloud, "stranger").await;
    let viewer = user(&cloud, "viewer").await;
    let projects = &cloud.projects;
    let (project_id, key) = issue(&cloud, owner).await;
    projects
        .set_member(owner, project_id, Some(viewer), None, Role::Viewer)
        .await
        .expect("grant viewer");
    assert_eq!(
        projects
            .issue_summary(viewer, &key.to_lowercase())
            .await
            .expect("visible"),
        IssueSummary {
            key: key.clone(),
            summary: "Example".to_owned(),
            resolved: false,
        },
    );
    for missing in [&key, "REF-99999"] {
        assert!(matches!(
            projects.issue_summary(stranger, missing).await,
            Err(Error::NotFound)
        ));
    }
    let membership = projects
        .members(owner, project_id)
        .await
        .expect("project membership")
        .into_iter()
        .find(|member| member.user_id == Some(viewer))
        .expect("viewer membership");
    assert_ne!(membership.id, viewer);
    projects
        .remove_member(owner, project_id, membership.id)
        .await
        .expect("revoke viewer");
    assert!(matches!(
        projects.issue_summary(viewer, &key).await,
        Err(Error::NotFound)
    ));
}

async fn issue(cloud: &Cloud, owner: i64) -> (i64, String) {
    let projects = &cloud.projects;
    let project = projects
        .create(
            owner,
            &NewProject {
                key: "REF".to_owned(),
                name: "Reference project".to_owned(),
                kind: "kanban".to_owned(),
                color: None,
                lead_id: None,
                description: None,
            },
        )
        .await
        .expect("project");
    let type_id = projects
        .config(owner, project.id)
        .await
        .expect("config")
        .types[0]
        .id;
    let issue = projects
        .create_issue(
            owner,
            project.id,
            &NewIssue {
                type_id,
                summary: "Example".to_owned(),
                description: None,
                priority: None,
                assignee_id: None,
                parent_id: None,
                sprint_id: None,
                status_id: None,
                labels: vec![],
                due_date: None,
                points: None,
                component_ids: vec![],
                version_ids: vec![],
            },
        )
        .await
        .expect("issue");
    (project.id, issue.issue.key)
}

async fn user(cloud: &Cloud, name: &str) -> i64 {
    cloud
        .users
        .create(NewUser {
            username: name.to_owned(),
            display_name: name.to_owned(),
            email: None,
            password: "a long enough test password".to_owned(),
            is_admin: false,
            quota_bytes: None,
        })
        .await
        .expect("user")
        .id
}
