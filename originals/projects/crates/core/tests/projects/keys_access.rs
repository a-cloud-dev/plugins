use super::*;

#[sqlx::test]
async fn issue_keys_count_up_per_project_and_stay_unique_under_concurrency(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    let ops = project(&w, anna, "OPS", "kanban").await;
    let first = issue(&w, anna, &web, "first").await;
    assert_eq!(first.issue.key, "WEB-1");
    assert_eq!(issue(&w, anna, &ops, "other").await.issue.key, "OPS-1");
    let task = type_id(&w, anna, web.id, "Task").await;
    let mut jobs = Vec::new();
    for n in 0..16 {
        let cloud = w.cloud.clone();
        let id = web.id;
        jobs.push(tokio::spawn(async move {
            cloud
                .projects
                .create_issue(
                    anna,
                    id,
                    &NewIssue {
                        type_id: task,
                        summary: format!("parallel {n}"),
                        ..NewIssue::default()
                    },
                )
                .await
                .expect("parallel")
                .issue
                .number
        }));
    }
    let mut numbers = Vec::new();
    for job in jobs {
        numbers.push(job.await.unwrap());
    }
    numbers.sort_unstable();
    assert_eq!(numbers, (2..18).collect::<Vec<i64>>());
}

#[sqlx::test]
async fn project_keys_are_validated_and_unique(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    project(&w, anna, "WEB", "scrum").await;
    for key in ["web", "W", "1AB", "TOOLONGKEY12", "A-B"] {
        let result = w
            .cloud
            .projects
            .create(
                anna,
                &NewProject {
                    key: key.to_owned(),
                    name: "x".to_owned(),
                    kind: "scrum".to_owned(),
                    color: None,
                    lead_id: None,
                    description: None,
                },
            )
            .await;
        if key == "web" {
            assert!(matches!(result, Err(Error::AlreadyExists(_))), "{key}");
        } else {
            assert!(matches!(result, Err(Error::Invalid { .. })), "{key}");
        }
    }
}

#[sqlx::test]
async fn people_outside_a_project_cannot_see_it_or_its_keys(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    let secret = issue(&w, anna, &web, "secret plan").await;
    assert!(matches!(
        w.cloud.projects.issue(ben, secret.issue.id).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.projects.project(ben, web.id).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.projects.issue_by_key(ben, "WEB-1").await,
        Err(Error::NotFound)
    ));
    assert!(
        w.cloud
            .projects
            .directory(ben, "", false)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        w.cloud
            .projects
            .quick_search(ben, "secret", 5)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        w.cloud
            .projects
            .quick_search(ben, "WEB-1", 5)
            .await
            .unwrap()
            .is_empty()
    );
    let found = w
        .cloud
        .projects
        .search(
            ben,
            &acloud_core::projects::Search {
                query: "text ~ secret",
                offset: 0,
                limit: 50,
            },
        )
        .await
        .unwrap();
    assert_eq!((found.total, found.issues.len()), (0, 0));
    assert!(matches!(
        w.cloud.projects.board(ben, web.id).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.projects.report(ben, web.id, None, 30).await,
        Err(Error::NotFound)
    ));
    let own = project(&w, ben, "BEN", "kanban").await;
    let mine = issue(&w, ben, &own, "mine").await;
    let link = w
        .cloud
        .projects
        .add_link(ben, mine.issue.id, "WEB-1", "relates")
        .await;
    assert!(matches!(link, Err(Error::Invalid { .. })));
    w.cloud
        .projects
        .add_link(anna, secret.issue.id, "BEN-1", "relates")
        .await
        .unwrap_err();
}
