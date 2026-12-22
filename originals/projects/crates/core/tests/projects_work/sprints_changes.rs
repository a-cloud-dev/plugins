use super::*;

#[sqlx::test]
async fn sprints_start_once_and_completing_moves_open_issues_on(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let web = project(&w, anna, "WEB", "scrum").await;
    let one = issue_of(&w, anna, &web, "one", "Task", None).await;
    let two = issue_of(&w, anna, &web, "two", "Task", None).await;
    let first = w
        .cloud
        .projects
        .create_sprint(anna, web.id, None)
        .await
        .unwrap();
    let second = w
        .cloud
        .projects
        .create_sprint(anna, web.id, Some("Next"))
        .await
        .unwrap();
    assert_eq!(first.name, "WEB Sprint 1");
    for id in [one.issue.id, two.issue.id] {
        w.cloud
            .projects
            .move_issue(
                anna,
                id,
                &MoveTo {
                    sprint_id: Some(Some(first.id)),
                    ..MoveTo::default()
                },
            )
            .await
            .unwrap();
    }
    w.cloud
        .projects
        .update_issue(
            anna,
            one.issue.id,
            &IssuePatch {
                points: Some(Some(5.0)),
                ..IssuePatch::default()
            },
        )
        .await
        .unwrap();
    let start = SprintStart {
        name: None,
        goal: "ship".to_owned(),
        starts_at: 1_000_000,
        ends_at: 1_000_000 + 14 * 86_400,
    };
    let started = w
        .cloud
        .projects
        .start_sprint(anna, first.id, &start)
        .await
        .unwrap();
    assert_eq!(
        (started.state.as_str(), started.committed_points),
        ("active", Some(5.0))
    );
    assert!(matches!(
        w.cloud.projects.start_sprint(anna, second.id, &start).await,
        Err(Error::Invalid { .. })
    ));
    let board = w.cloud.projects.board(anna, web.id).await.unwrap();
    assert_eq!(board.issues.len(), 2);
    let done = w
        .cloud
        .projects
        .config(anna, web.id)
        .await
        .unwrap()
        .statuses
        .iter()
        .find(|s| s.name == "Done")
        .unwrap()
        .id;
    w.cloud
        .projects
        .transition(anna, one.issue.id, done)
        .await
        .unwrap();
    let closed = w
        .cloud
        .projects
        .complete_sprint(anna, first.id, Some(second.id))
        .await
        .unwrap();
    assert_eq!(
        (closed.state.as_str(), closed.completed_points),
        ("closed", Some(5.0))
    );
    let moved = w.cloud.projects.issue(anna, two.issue.id).await.unwrap();
    assert_eq!(moved.issue.sprint_id, Some(second.id));
    let kept = w.cloud.projects.issue(anna, one.issue.id).await.unwrap();
    assert_eq!(kept.issue.sprint_id, Some(first.id));
    let report = w
        .cloud
        .projects
        .report(anna, web.id, Some(first.id), 30)
        .await
        .unwrap();
    assert_eq!(report.velocity.len(), 1);
    assert!((report.velocity[0].completed - 5.0).abs() < f64::EPSILON);
    assert!(!report.burndown.is_empty());
    assert_eq!(report.flow.len(), 30);
}

#[sqlx::test]
async fn changes_are_logged_comments_mention_and_watchers_are_notified(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    w.cloud
        .projects
        .set_member(anna, web.id, Some(ben), None, Role::Member)
        .await
        .unwrap();
    let one = issue_of(&w, anna, &web, "one", "Bug", None).await;
    let patch = IssuePatch {
        summary: Some("renamed".to_owned()),
        priority: Some(5),
        assignee_id: Some(Some(ben)),
        labels: Some(vec!["ui".to_owned(), "UI".to_owned(), "api".to_owned()]),
        due_date: Some(Some("2027-01-31".to_owned())),
        ..IssuePatch::default()
    };
    let updated = w
        .cloud
        .projects
        .update_issue(anna, one.issue.id, &patch)
        .await
        .unwrap();
    assert_eq!(updated.issue.labels, vec!["ui", "api"]);
    let fields: Vec<_> = updated.activity.iter().map(|a| a.field.as_str()).collect();
    for expected in ["summary", "priority", "assignee", "labels", "dueDate"] {
        assert!(fields.contains(&expected), "{expected}");
    }
    let summary = updated
        .activity
        .iter()
        .find(|a| a.field == "summary")
        .unwrap();
    assert_eq!(
        (summary.old_value.as_deref(), summary.new_value.as_deref()),
        (Some("one"), Some("renamed"))
    );
    let notices = w.cloud.projects.notices(ben).await.unwrap();
    assert_eq!(
        notices.iter().map(|n| n.kind.as_str()).collect::<Vec<_>>(),
        vec!["assigned"]
    );
    w.cloud
        .projects
        .add_comment(anna, one.issue.id, &text("please look @ben"))
        .await
        .unwrap();
    let kinds: Vec<_> = w
        .cloud
        .projects
        .notices(ben)
        .await
        .unwrap()
        .into_iter()
        .map(|n| n.kind)
        .collect();
    assert!(kinds.contains(&"mentioned".to_owned()));
    assert_eq!(w.cloud.projects.unread(ben).await.unwrap(), 2);
    w.cloud.projects.read_notices(ben, None).await.unwrap();
    assert_eq!(w.cloud.projects.unread(ben).await.unwrap(), 0);
    assert!(w.cloud.projects.notices(anna).await.unwrap().is_empty());
    let work = w.cloud.projects.work(ben).await.unwrap();
    assert_eq!(work.assigned.len(), 1);
    assert!(matches!(
        w.cloud
            .projects
            .update_issue(
                anna,
                one.issue.id,
                &IssuePatch {
                    priority: Some(9),
                    ..IssuePatch::default()
                }
            )
            .await,
        Err(Error::Invalid { .. })
    ));
    assert!(matches!(
        w.cloud
            .projects
            .update_issue(
                anna,
                one.issue.id,
                &IssuePatch {
                    assignee_id: Some(Some(999)),
                    ..IssuePatch::default()
                }
            )
            .await,
        Err(Error::Invalid { .. })
    ));
}

#[sqlx::test]
async fn hierarchy_links_and_attachments_follow_the_rules(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let web = project(&w, anna, "WEB", "scrum").await;
    let epic = issue_of(&w, anna, &web, "epic", "Epic", None).await;
    let story = issue_of(&w, anna, &web, "story", "Story", Some(epic.issue.id)).await;
    let sub = issue_of(&w, anna, &web, "sub", "Subtask", Some(story.issue.id)).await;
    assert_eq!(sub.issue.parent_key.as_deref(), Some("WEB-2"));
    let config = w.cloud.projects.config(anna, web.id).await.unwrap();
    let task = config.types.iter().find(|t| t.name == "Task").unwrap().id;
    let bad = w
        .cloud
        .projects
        .create_issue(
            anna,
            web.id,
            &NewIssue {
                type_id: task,
                summary: "x".to_owned(),
                parent_id: Some(sub.issue.id),
                ..NewIssue::default()
            },
        )
        .await;
    assert!(matches!(bad, Err(Error::Invalid { .. })));
    w.cloud
        .projects
        .add_link(anna, story.issue.id, "web-1", "blocks")
        .await
        .unwrap();
    let detail = w.cloud.projects.issue(anna, story.issue.id).await.unwrap();
    assert_eq!(
        (
            detail.links.len(),
            detail.links[0].outward,
            detail.links[0].other.as_str()
        ),
        (1, true, "WEB-1")
    );
    let inbound = w.cloud.projects.issue(anna, epic.issue.id).await.unwrap();
    assert!(!inbound.links[0].outward);
    assert_eq!(detail.subtasks.len(), 1);
    let root = root_id(&w, anna).await;
    let secret = file(&w, anna, root, "plan.txt", "secret").await;
    w.cloud
        .projects
        .set_member(anna, web.id, Some(ben), None, Role::Member)
        .await
        .unwrap();
    assert!(
        w.cloud
            .projects
            .attach_file(ben, story.issue.id, secret.node.id)
            .await
            .is_err()
    );
    w.cloud
        .projects
        .attach_file(anna, story.issue.id, secret.node.id)
        .await
        .unwrap();
    let seen_by_ben = w.cloud.projects.issue(ben, story.issue.id).await.unwrap();
    assert!(!seen_by_ben.attachments[0].accessible);
    assert_eq!(seen_by_ben.attachments[0].name, None);
    let seen_by_anna = w.cloud.projects.issue(anna, story.issue.id).await.unwrap();
    assert_eq!(
        seen_by_anna.attachments[0].name.as_deref(),
        Some("plan.txt")
    );
    share_with(
        &w,
        anna,
        secret.node.id,
        ben,
        acloud_core::files::Permissions::VIEWER,
    )
    .await;
    assert!(
        w.cloud
            .projects
            .issue(ben, story.issue.id)
            .await
            .unwrap()
            .attachments[0]
            .accessible
    );
}

#[sqlx::test]
async fn a_person_who_muted_projects_gets_no_notices_while_others_still_do(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let cleo = user(&w, "cleo").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    for member in [ben, cleo] {
        w.cloud
            .projects
            .set_member(anna, web.id, Some(member), None, Role::Member)
            .await
            .unwrap();
    }
    w.cloud
        .notifications
        .set_enabled(ben, "projects", false)
        .await
        .unwrap();
    let one = issue_of(&w, anna, &web, "one", "Bug", None).await;
    w.cloud
        .projects
        .add_comment(anna, one.issue.id, &text("look @ben and @cleo"))
        .await
        .unwrap();
    assert_eq!(w.cloud.projects.unread(ben).await.unwrap(), 0);
    assert_eq!(w.cloud.projects.unread(cleo).await.unwrap(), 1);
}
