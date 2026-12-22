use super::*;

#[sqlx::test]
async fn roles_decide_who_may_edit_and_groups_grant_access(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let vera = user(&w, "vera").await;
    let mia = user(&w, "mia").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    let one = issue(&w, anna, &web, "one").await;
    invite(&w, anna, web.id, vera, Role::Viewer).await;
    assert!(w.cloud.projects.issue(vera, one.issue.id).await.is_ok());
    let patch = IssuePatch {
        summary: Some("changed".to_owned()),
        ..IssuePatch::default()
    };
    assert!(matches!(
        w.cloud
            .projects
            .update_issue(vera, one.issue.id, &patch)
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(w.cloud.projects.add_comment(vera, one.issue.id, &serde_json::json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"hi"}]}]})).await, Err(Error::Forbidden)));
    assert!(matches!(
        w.cloud
            .projects
            .create_issue(
                vera,
                web.id,
                &NewIssue {
                    type_id: one.issue.type_id,
                    summary: "x".to_owned(),
                    ..NewIssue::default()
                }
            )
            .await,
        Err(Error::Forbidden)
    ));
    let group = w.cloud.groups.create("builders").await.unwrap();
    w.cloud.groups.set_members(group.id, &[mia]).await.unwrap();
    assert!(w.cloud.projects.issue(mia, one.issue.id).await.is_err());
    w.cloud
        .projects
        .set_member(anna, web.id, None, Some(group.id), Role::Member)
        .await
        .unwrap();
    assert!(
        w.cloud
            .projects
            .update_issue(mia, one.issue.id, &patch)
            .await
            .is_ok()
    );
    assert!(matches!(
        w.cloud
            .projects
            .set_member(mia, web.id, Some(vera), None, Role::Admin)
            .await,
        Err(Error::Forbidden)
    ));
    let last = w.cloud.projects.members(anna, web.id).await.unwrap();
    let admin_row = last.iter().find(|m| m.user_id == Some(anna)).unwrap().id;
    assert!(matches!(
        w.cloud
            .projects
            .remove_member(anna, web.id, admin_row)
            .await,
        Err(Error::Invalid { .. })
    ));
}

#[sqlx::test]
async fn the_workflow_allows_only_configured_transitions_and_sets_the_resolution(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    let one = issue(&w, anna, &web, "one").await;
    let done = status(&w, anna, web.id, "Done").await;
    let todo = status(&w, anna, web.id, "To Do").await;
    let config = w.cloud.projects.config(anna, web.id).await.unwrap();
    for transition in config.transitions.iter().filter(|t| t.to_status_id == done) {
        w.cloud
            .projects
            .change_config(
                anna,
                web.id,
                &acloud_core::projects::ConfigChange::RemoveTransition { id: transition.id },
            )
            .await
            .unwrap();
    }
    let refused = w.cloud.projects.transition(anna, one.issue.id, done).await;
    assert!(matches!(
        refused,
        Err(Error::Invalid {
            field: "status",
            ..
        })
    ));
    w.cloud
        .projects
        .change_config(
            anna,
            web.id,
            &acloud_core::projects::ConfigChange::AddTransition {
                name: "Finish".to_owned(),
                from_status_id: Some(todo),
                to_status_id: done,
            },
        )
        .await
        .unwrap();
    let finished = w
        .cloud
        .projects
        .transition(anna, one.issue.id, done)
        .await
        .unwrap();
    assert_eq!(finished.resolution.as_deref(), Some("Done"));
    assert!(finished.issue.resolved);
    let log: Vec<_> = finished.activity.iter().map(|a| a.field.as_str()).collect();
    assert!(log.contains(&"status") && log.contains(&"resolution"));
    let reopened = w
        .cloud
        .projects
        .transition(anna, one.issue.id, todo)
        .await
        .unwrap();
    assert_eq!(reopened.resolution, None);
    assert!(!reopened.issue.resolved);
}

#[sqlx::test]
async fn ranking_places_issues_between_neighbours_and_survives_concurrent_moves(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    let mut ids = Vec::new();
    for n in 0..6 {
        ids.push(issue(&w, anna, &web, &format!("i{n}")).await.issue.id);
    }
    w.cloud
        .projects
        .move_issue(
            anna,
            ids[5],
            &MoveTo {
                before_id: Some(ids[0]),
                ..MoveTo::default()
            },
        )
        .await
        .unwrap();
    w.cloud
        .projects
        .move_issue(
            anna,
            ids[0],
            &MoveTo {
                after_id: Some(ids[3]),
                before_id: Some(ids[4]),
                ..MoveTo::default()
            },
        )
        .await
        .unwrap();
    let order = |page: acloud_core::projects::Page| {
        page.issues.into_iter().map(|i| i.id).collect::<Vec<_>>()
    };
    let page = w
        .cloud
        .projects
        .search(
            anna,
            &acloud_core::projects::Search {
                query: "project = WEB ORDER BY rank ASC",
                offset: 0,
                limit: 50,
            },
        )
        .await
        .unwrap();
    assert_eq!(
        order(page),
        vec![ids[5], ids[1], ids[2], ids[3], ids[0], ids[4]]
    );
    let mut jobs = Vec::new();
    for _ in 0..8 {
        let cloud = w.cloud.clone();
        let (moved, after) = (ids[1], ids[2]);
        jobs.push(tokio::spawn(async move {
            cloud
                .projects
                .move_issue(
                    anna,
                    moved,
                    &MoveTo {
                        after_id: Some(after),
                        ..MoveTo::default()
                    },
                )
                .await
                .is_ok()
        }));
    }
    for job in jobs {
        assert!(job.await.unwrap());
    }
    let page = w
        .cloud
        .projects
        .search(
            anna,
            &acloud_core::projects::Search {
                query: "project = WEB ORDER BY rank ASC",
                offset: 0,
                limit: 50,
            },
        )
        .await
        .unwrap();
    let ranks: Vec<_> = page.issues.iter().map(|i| i.rank.clone()).collect();
    let mut sorted = ranks.clone();
    sorted.sort();
    assert_eq!(ranks, sorted);
    let ids_after: Vec<_> = page.issues.iter().map(|i| i.id).collect();
    let pos = |id: i64| ids_after.iter().position(|x| *x == id).unwrap();
    assert_eq!(pos(ids[1]), pos(ids[2]) + 1);
}
