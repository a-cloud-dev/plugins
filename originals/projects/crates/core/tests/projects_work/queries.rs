use super::*;

#[sqlx::test]
async fn the_query_language_filters_sorts_and_is_not_an_injection_path(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let web = project(&w, anna, "WEB", "kanban").await;
    let ops = project(&w, anna, "OPS", "kanban").await;
    w.cloud
        .projects
        .set_member(anna, web.id, Some(ben), None, Role::Member)
        .await
        .unwrap();
    let a = issue_of(&w, anna, &web, "login page broken", "Bug", None).await;
    let b = issue_of(&w, anna, &web, "write docs", "Task", None).await;
    let c = issue_of(&w, anna, &ops, "rotate keys", "Task", None).await;
    w.cloud
        .projects
        .update_issue(
            anna,
            a.issue.id,
            &IssuePatch {
                assignee_id: Some(Some(ben)),
                priority: Some(5),
                labels: Some(vec!["ui".to_owned()]),
                due_date: Some(Some("2020-01-01".to_owned())),
                ..IssuePatch::default()
            },
        )
        .await
        .unwrap();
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
        .transition(anna, b.issue.id, done)
        .await
        .unwrap();
    assert_eq!(
        found(
            &w,
            ben,
            "project = WEB AND status != Done AND assignee = currentUser() ORDER BY priority DESC"
        )
        .await
        .unwrap(),
        vec!["WEB-1"]
    );
    assert_eq!(
        found(&w, anna, "project = OPS").await.unwrap(),
        vec!["OPS-1"]
    );
    assert_eq!(
        found(&w, anna, "statusCategory = done").await.unwrap(),
        vec!["WEB-2"]
    );
    assert_eq!(
        found(&w, anna, "labels = ui or key = OPS-1 order by key asc")
            .await
            .unwrap(),
        vec!["OPS-1", "WEB-1"]
    );
    assert_eq!(
        found(&w, anna, "text ~ 'LOGIN' AND due < 2021-01-01")
            .await
            .unwrap(),
        vec!["WEB-1"]
    );
    assert_eq!(
        found(
            &w,
            anna,
            "assignee is empty and project in (WEB) and type not in (Bug)"
        )
        .await
        .unwrap(),
        vec!["WEB-2"]
    );
    assert_eq!(
        found(&w, anna, "priority >= high").await.unwrap(),
        vec!["WEB-1"]
    );
    assert_eq!(
        found(&w, anna, "updated > -1d AND created >= startOfDay()")
            .await
            .unwrap()
            .len(),
        3
    );
    assert!(found(&w, ben, "project = OPS").await.unwrap().is_empty());
    let _ = c;
    for hostile in [
        "summary ~ \"'; DROP TABLE issues; --\"",
        "labels = \"x') OR 1=1 --\"",
        "status in ('a', 'b\\') OR (1=1')",
        "assignee = \"\\\" OR 1=1 --\"",
        "key = \"WEB-1' OR '1'='1\"",
        "text ~ '%_\\\\'",
    ] {
        let result = found(&w, ben, hostile).await;
        assert!(
            result.as_ref().map_or(true, Vec::is_empty),
            "{hostile}: {result:?}"
        );
    }
    for broken in [
        "1=1; DROP TABLE issues",
        "project = WEB) OR (1=1",
        "UNION SELECT * FROM users",
        "status = Done garbage",
        "foo = bar",
        "created > yesterday",
    ] {
        assert!(
            matches!(
                found(&w, ben, broken).await,
                Err(Error::Invalid { field: "query", .. })
            ),
            "{broken}"
        );
    }
    assert!(matches!(
        found(&w, ben, &format!("summary ~ {}", "a".repeat(5000))).await,
        Err(Error::Invalid { .. })
    ));
    let alive: i64 = sqlx::query_scalar("SELECT count(*) FROM issues")
        .fetch_one(&w.db)
        .await
        .unwrap();
    assert_eq!(alive, 3);
    let capped = w
        .cloud
        .projects
        .search(
            anna,
            &Search {
                query: "",
                offset: 0,
                limit: 100_000,
            },
        )
        .await
        .unwrap();
    assert_eq!(capped.total, 3);
}

#[sqlx::test]
async fn saved_filters_can_be_shared_with_people_and_run(db: PgPool) {
    let w = world(db);
    let anna = user(&w, "anna").await;
    let ben = user(&w, "ben").await;
    let filter = w
        .cloud
        .projects
        .save_filter(
            anna,
            None,
            "Open bugs",
            "type = Bug AND statusCategory != done",
        )
        .await
        .unwrap();
    assert!(w.cloud.projects.filters(ben).await.unwrap().is_empty());
    w.cloud
        .projects
        .share_filter(anna, filter.id, Some(ben), None)
        .await
        .unwrap();
    let seen = w.cloud.projects.filters(ben).await.unwrap();
    assert_eq!(
        (seen.len(), seen[0].mine, seen[0].owner_name.as_str()),
        (1, false, "anna")
    );
    assert!(
        w.cloud
            .projects
            .save_filter(ben, Some(filter.id), "mine now", "type = Bug")
            .await
            .is_err()
    );
    assert!(
        w.cloud
            .projects
            .delete_filter(ben, filter.id)
            .await
            .is_err()
    );
    assert!(matches!(
        w.cloud
            .projects
            .save_filter(anna, None, "bad", "status ==")
            .await,
        Err(Error::Invalid { .. })
    ));
    w.cloud
        .projects
        .delete_filter(anna, filter.id)
        .await
        .unwrap();
    assert!(w.cloud.projects.filters(ben).await.unwrap().is_empty());
}
