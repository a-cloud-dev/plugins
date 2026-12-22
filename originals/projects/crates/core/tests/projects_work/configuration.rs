use super::*;

#[sqlx::test]
async fn custom_fields_stay_typed_and_configuration_needs_an_administrator(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    w.cloud
        .projects
        .set_member(anna, web.id, Some(ben), None, Role::Member)
        .await
        .unwrap();
    let add = ConfigChange::AddField {
        name: "Effort".to_owned(),
        kind: "number".to_owned(),
        options: vec![],
    };
    assert!(matches!(
        w.cloud.projects.change_config(ben, web.id, &add).await,
        Err(Error::Forbidden)
    ));
    let config = w
        .cloud
        .projects
        .change_config(anna, web.id, &add)
        .await
        .unwrap();
    let field = config.fields[0].id.to_string();
    let one = issue_of(&w, ben, &web, "one", "Task", None).await;
    let good = IssuePatch {
        values: Some([(field.clone(), Some(json!(3)))].into()),
        ..IssuePatch::default()
    };
    assert_eq!(
        w.cloud
            .projects
            .update_issue(ben, one.issue.id, &good)
            .await
            .unwrap()
            .values[&field],
        json!(3)
    );
    let bad = IssuePatch {
        values: Some([(field, Some(json!("many")))].into()),
        ..IssuePatch::default()
    };
    assert!(matches!(
        w.cloud.projects.update_issue(ben, one.issue.id, &bad).await,
        Err(Error::Invalid { .. })
    ));
    let wip = ConfigChange::SetColumns {
        columns: vec![acloud_core::projects::ColumnInput {
            name: "Only".to_owned(),
            wip_limit: Some(2),
            status_ids: vec![],
        }],
    };
    assert!(matches!(
        w.cloud.projects.change_config(anna, web.id, &wip).await,
        Err(Error::Invalid { .. })
    ));
}

#[sqlx::test]
async fn due_reminders_reach_assignees_once_and_skip_far_dates(db: PgPool) {
    let w = world(db);
    let owner = user(&w, "reminder-owner").await;
    let p = project(&w, owner, "REM", "kanban").await;
    let due = issue_of(&w, owner, &p, "Pay the invoice", "Task", None).await;
    let far = issue_of(&w, owner, &p, "Far away", "Task", None).await;
    for (id, date) in [(due.issue.id, "2000-01-01"), (far.issue.id, "2999-01-01")] {
        let patch = IssuePatch {
            assignee_id: Some(Some(owner)),
            due_date: Some(Some(date.to_owned())),
            ..IssuePatch::default()
        };
        w.cloud
            .projects
            .update_issue(owner, id, &patch)
            .await
            .expect("patch");
    }
    assert_eq!(w.cloud.projects.remind_due().await.expect("first"), 1);
    assert_eq!(w.cloud.projects.remind_due().await.expect("second"), 0);
    let notices = w.cloud.projects.notices(owner).await.expect("notices");
    assert!(
        notices
            .iter()
            .any(|n| n.kind == "due" && n.issue_key == due.issue.key)
    );
}
